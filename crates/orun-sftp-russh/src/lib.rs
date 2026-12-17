use std::{
    borrow::Cow,
    collections::HashMap,
    io,
    pin::Pin,
    sync::Arc,
    task::{Context, Poll},
    time::Duration,
};

use orun_sftp_core::{
    AccessMode, BackendError, BackendHandle, OpenOptions, RemoteDirectoryEntry, RemoteFileSystem,
    RemoteMetadata, RemoteObjectKind,
};
use russh::{
    client::{self, Handle},
    ChannelMsg,
    keys::{PublicKey, PublicKeyOrCertificate},
};
use russh_sftp::{
    client::{error::Error as SftpError, RawSftpSession},
    extensions::FSYNC,
    protocol::{FileAttributes, FileType, OpenFlags, SftpHandle, StatusCode},
};
use tokio::{
    io::{AsyncRead, AsyncWrite, ReadBuf},
    net::TcpStream,
    runtime::{Builder, Runtime},
};

const MAX_READ_PACKET: usize = 32 * 1024;
const MAX_WRITE_PACKET: usize = 32 * 1024;

pub struct ConnectionConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    /// A complete OpenSSH public-key line, pinned to this profile and host.
    pub host_key_openssh: String,
    /// Absolute remote directory to expose through this profile.
    pub remote_root: String,
    pub connect_timeout: Duration,
    pub request_timeout: Duration,
}

struct PinnedHostKey {
    expected: PublicKey,
}

impl client::Handler for PinnedHostKey {
    type Error = Box<dyn std::error::Error + Send + Sync>;

    async fn check_server_key(
        &mut self,
        presented: &PublicKeyOrCertificate,
    ) -> Result<bool, Self::Error> {
        // Certificates are deliberately not accepted until a CA trust model exists.
        let accepted = presented.certificate().is_none()
            && presented.public_key().key_data() == self.expected.key_data();
        trace_event(if accepted {
            "server host key accepted"
        } else {
            "server host key rejected"
        });
        Ok(accepted)
    }

    async fn kex_done(
        &mut self,
        _shared_secret: Option<&[u8]>,
        _names: &russh::Names,
        _session: &mut client::Session,
    ) -> Result<(), Self::Error> {
        trace_event("SSH key exchange completion callback entered");
        trace_event("SSH key exchange completion callback finished");
        Ok(())
    }
}


struct TracedTcpStream {
    inner: TcpStream,
    read_calls: usize,
    write_calls: usize,
    flush_calls: usize,
}

impl TracedTcpStream {
    fn new(inner: TcpStream) -> Self {
        Self {
            inner,
            read_calls: 0,
            write_calls: 0,
            flush_calls: 0,
        }
    }
}

impl AsyncRead for TracedTcpStream {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buffer: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let this = self.as_mut().get_mut();
        let call = this.read_calls;
        this.read_calls += 1;
        let before = buffer.filled().len();
        let result = Pin::new(&mut this.inner).poll_read(cx, buffer);
        if call < 24 {
            let detail = match &result {
                Poll::Ready(Ok(())) => format!("ready bytes={}", buffer.filled().len() - before),
                Poll::Ready(Err(error)) => format!("error={error}"),
                Poll::Pending => "pending".to_owned(),
            };
            trace_event(&format!("TCP poll_read #{call}: {detail}"));
        }
        result
    }
}

impl AsyncWrite for TracedTcpStream {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        bytes: &[u8],
    ) -> Poll<io::Result<usize>> {
        let this = self.as_mut().get_mut();
        let call = this.write_calls;
        this.write_calls += 1;
        let result = Pin::new(&mut this.inner).poll_write(cx, bytes);
        if call < 24 {
            let detail = match &result {
                Poll::Ready(Ok(written)) => format!("ready bytes={written}"),
                Poll::Ready(Err(error)) => format!("error={error}"),
                Poll::Pending => "pending".to_owned(),
            };
            trace_event(&format!("TCP poll_write #{call}: offered={} {detail}", bytes.len()));
        }
        result
    }

    fn poll_flush(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<io::Result<()>> {
        let this = self.as_mut().get_mut();
        let call = this.flush_calls;
        this.flush_calls += 1;
        let result = Pin::new(&mut this.inner).poll_flush(cx);
        if call < 24 {
            let detail = match &result {
                Poll::Ready(Ok(())) => "ready".to_owned(),
                Poll::Ready(Err(error)) => format!("error={error}"),
                Poll::Pending => "pending".to_owned(),
            };
            trace_event(&format!("TCP poll_flush #{call}: {detail}"));
        }
        result
    }

    fn poll_shutdown(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<io::Result<()>> {
        Pin::new(&mut self.as_mut().get_mut().inner).poll_shutdown(cx)
    }
}

struct OpenHandle {
    remote: SftpHandle,
    access: AccessMode,
}

pub struct RusshBackend {
    runtime: Runtime,
    _ssh: Handle<PinnedHostKey>,
    sftp: RawSftpSession,
    remote_root: String,
    fsync_supported: bool,
    handles: HashMap<u64, OpenHandle>,
    next_handle: Option<u64>,
}

impl RusshBackend {
    pub fn connect(config: ConnectionConfig) -> Result<Self, BackendError> {
        let expected_key = PublicKey::from_openssh(&config.host_key_openssh)
            .map_err(|_| BackendError::InvalidInput)?;
        let runtime = Builder::new_multi_thread().worker_threads(2)
            .enable_all()
            .build()
            .map_err(|_| BackendError::Other)?;

        // Password authentication does not depend on RFC 8308 extension data.
        // Do not advertise ext-info-c until the Redox post-KEX session path is
        // verified; the guest currently stalls while processing OpenSSH's
        // unsolicited EXT_INFO packet. Preserve strict-KEX and crypto offers.
        let mut ssh_config = client::Config::default();
        let mut kex = ssh_config.preferred.kex.to_vec();
        kex.retain(|algorithm| {
            *algorithm != russh::kex::EXTENSION_SUPPORT_AS_CLIENT
                && *algorithm != russh::kex::EXTENSION_SUPPORT_AS_SERVER
        });
        ssh_config.preferred.kex = Cow::Owned(kex);
        trace_event("disabled optional SSH EXT_INFO negotiation");

        let connect_timeout = config.connect_timeout;
        let request_timeout = config.request_timeout;
        trace_event("starting SSH TCP and key-exchange handshake");
        let (ssh, sftp, remote_root, fsync_supported) = runtime.block_on(async move {
            let stream = tokio::time::timeout(
                connect_timeout,
                TcpStream::connect((config.host.as_str(), config.port)),
            )
            .await
            .map_err(|_| BackendError::TimedOut)?
            .map_err(|error| {
                debug_error("TCP connection", &error);
                BackendError::Disconnected
            })?;
            trace_event("TCP socket connected; starting SSH key exchange");
            let mut ssh = tokio::time::timeout(
                connect_timeout,
                client::connect_stream(
                    Arc::new(ssh_config),
                    TracedTcpStream::new(stream),
                    PinnedHostKey {
                        expected: expected_key,
                    },
                ),
            )
            .await
            .map_err(|_| BackendError::TimedOut)?
            .map_err(|error| {
                debug_error("SSH connection", &error);
                BackendError::Disconnected
            })?;

            trace_event("SSH transport established; allowing the Russh session driver to finish initial KEX dispatch");
            // connect_stream resolves as soon as the KEX completion signal is
            // delivered. Russh sends that signal immediately before it marks
            // the session KEX state idle. Yield once so the spawned session
            // driver can finish that transition and flush its initial packets
            // before the first authentication request is queued.
            tokio::task::yield_now().await;
            trace_event(&format!("Russh session driver ready for authentication; closed={}", ssh.is_closed()));
            trace_event("queuing SSH password authentication request");
            let authenticated = tokio::time::timeout(
                connect_timeout,
                ssh.authenticate_password(&config.username, &config.password),
            )
            .await
            .map_err(|_| BackendError::TimedOut)?
            .map_err(|error| {
                debug_error("SSH authentication", &error);
                BackendError::Disconnected
            })?;
            trace_event("SSH password authentication response received");
            if !authenticated.success() {
                trace_event("SSH password authentication rejected");
                return Err(BackendError::PermissionDenied);
            }
            trace_event("SSH password authentication accepted");

            let mut channel = tokio::time::timeout(connect_timeout, ssh.channel_open_session())
                .await
                .map_err(|_| BackendError::TimedOut)?
                .map_err(|error| {
                    debug_error("SSH channel open", &error);
                    BackendError::Disconnected
                })?;
            trace_event("SSH session channel opened; requesting SFTP subsystem");
            // Channel::request_subsystem only enqueues a ChannelMsg for the
            // Russh session driver; its completion does not mean the packet
            // reached the wire or that the server accepted it. Wait for the
            // channel-level acknowledgement before handing the stream to the
            // SFTP codec, otherwise its INIT read can race the request dispatch.
            tokio::time::timeout(connect_timeout, channel.request_subsystem(true, "sftp"))
                .await
                .map_err(|_| BackendError::TimedOut)?
                .map_err(|error| {
                    debug_error("SFTP subsystem request", &error);
                    BackendError::Disconnected
                })?;
            trace_event("SFTP subsystem request queued; awaiting SSH channel acknowledgement");
            let acknowledgement = tokio::time::timeout(connect_timeout, channel.wait())
                .await
                .map_err(|_| BackendError::TimedOut)?;
            let Some(acknowledgement) = acknowledgement else {
                trace_event("SSH session channel closed before subsystem acknowledgement");
                return Err(BackendError::Disconnected);
            };
            trace_event(&format!("received SSH channel response: {acknowledgement:?}"));
            match acknowledgement {
                ChannelMsg::Success => trace_event("SSH peer accepted the SFTP subsystem"),
                ChannelMsg::Failure => {
                    trace_event("SSH peer rejected the SFTP subsystem");
                    return Err(BackendError::Unsupported);
                }
                other => {
                    debug_error("unexpected SFTP subsystem acknowledgement", &other);
                    return Err(BackendError::Disconnected);
                }
            }
            trace_event("SFTP subsystem acknowledged; initializing SFTP protocol");
            let sftp = RawSftpSession::new(channel.into_stream());
            sftp.set_timeout(request_timeout.as_secs());
            let version = tokio::time::timeout(request_timeout, sftp.init())
                .await
                .map_err(|_| BackendError::TimedOut)?
                .map_err(map_sftp_error)?;
            trace_event("SFTP protocol initialized; resolving remote root");
            let fsync_supported = version
                .extensions
                .get(FSYNC)
                .is_some_and(|version| version == "1");

            let root_reply = tokio::time::timeout(
                request_timeout,
                sftp.realpath(config.remote_root.clone()),
            )
            .await
            .map_err(|_| BackendError::TimedOut)?
            .map_err(map_sftp_error)?;
            let remote_root = root_reply
                .files
                .first()
                .map(|file| file.filename.to_string())
                .filter(|path| path.starts_with('/'))
                .ok_or(BackendError::InvalidInput)?;

            trace_event("remote root resolved; SFTP backend ready");
            Ok::<_, BackendError>((ssh, sftp, remote_root, fsync_supported))
        })?;

        Ok(Self {
            runtime,
            _ssh: ssh,
            sftp,
            remote_root,
            fsync_supported,
            handles: HashMap::new(),
            next_handle: Some(1),
        })
    }

    fn canonical_path(&mut self, path: &str) -> Result<String, BackendError> {
        let reply = self
            .runtime
            .block_on(self.sftp.realpath(path.to_owned()))
            .map_err(map_sftp_error)?;
        let canonical = reply
            .files
            .first()
            .map(|file| file.filename.to_string())
            .filter(|path| path.starts_with('/'))
            .ok_or(BackendError::InvalidInput)?;
        ensure_within_root(&self.remote_root, &canonical)?;
        Ok(canonical)
    }

    fn validate_existing_path(&mut self, path: &str) -> Result<String, BackendError> {
        match self.canonical_path(path) {
            Ok(canonical) => Ok(canonical),
            // A dangling symlink has no REALPATH target, but LSTAT/unlink/rename
            // still operate on the link itself. Its canonical parent is enough
            // to prove that the link's directory entry is inside the profile.
            Err(BackendError::NotFound) => self.canonical_new_path(path),
            Err(error) => Err(error),
        }
    }

    fn path_exists(&mut self, path: &str) -> Result<bool, BackendError> {
        match self.runtime.block_on(self.sftp.lstat(path.to_owned())) {
            Ok(_) => Ok(true),
            Err(SftpError::Status(status)) if status.status_code == StatusCode::NoSuchFile => {
                Ok(false)
            }
            Err(error) => Err(map_sftp_error(error)),
        }
    }

    fn canonical_new_path(&mut self, path: &str) -> Result<String, BackendError> {
        let (parent, name) = path.rsplit_once('/').ok_or(BackendError::InvalidInput)?;
        if name.is_empty() || name == "." || name == ".." || name.contains('/') {
            return Err(BackendError::InvalidInput);
        }
        let parent = if parent.is_empty() { "/" } else { parent };
        let canonical_parent = self.canonical_path(parent)?;
        let candidate = if canonical_parent == "/" {
            format!("/{name}")
        } else {
            format!("{canonical_parent}/{name}")
        };
        ensure_within_root(&self.remote_root, &candidate)?;
        Ok(candidate)
    }

    fn insert_handle(
        &mut self,
        remote: SftpHandle,
        access: AccessMode,
    ) -> Result<BackendHandle, BackendError> {
        let id = self.next_handle.ok_or(BackendError::Other)?;
        self.next_handle = id.checked_add(1);
        self.handles.insert(id, OpenHandle { remote, access });
        Ok(BackendHandle(id))
    }

    fn open_handle(&self, handle: BackendHandle) -> Result<&OpenHandle, BackendError> {
        self.handles.get(&handle.0).ok_or(BackendError::InvalidHandle)
    }

}

impl RemoteFileSystem for RusshBackend {
    fn open(
        &mut self,
        path: &str,
        access: AccessMode,
        options: OpenOptions,
    ) -> Result<BackendHandle, BackendError> {
        // REALPATH may normalize a nonexistent leaf on some servers, so use
        // LSTAT—not REALPATH success—to decide whether the object exists.
        let exists = self.path_exists(path)?;
        if exists && options.create && options.exclusive {
            return Err(BackendError::AlreadyExists);
        }
        if !exists && !options.create {
            return Err(BackendError::NotFound);
        }
        let canonical = if exists {
            self.canonical_path(path)?
        } else {
            self.canonical_new_path(path)?
        };

        let mut flags = match access {
            AccessMode::ReadOnly => OpenFlags::READ,
            AccessMode::WriteOnly => OpenFlags::WRITE,
            AccessMode::ReadWrite => OpenFlags::READ | OpenFlags::WRITE,
        };
        if options.create {
            flags |= OpenFlags::CREATE;
        }
        if options.exclusive {
            flags |= OpenFlags::EXCLUDE;
        }
        if options.truncate {
            flags |= OpenFlags::TRUNCATE;
        }

        let opened = self
            .runtime
            .block_on(self.sftp.open(canonical, flags, FileAttributes::empty()))
            .map_err(map_sftp_error)?;
        match self.insert_handle(opened.handle.clone(), access) {
            Ok(handle) => Ok(handle),
            Err(error) => {
                let _ = self.runtime.block_on(self.sftp.close(opened.handle));
                Err(error)
            }
        }
    }

    fn close(&mut self, handle: BackendHandle) -> Result<(), BackendError> {
        let open = self.handles.remove(&handle.0).ok_or(BackendError::InvalidHandle)?;
        self.runtime
            .block_on(self.sftp.close(open.remote))
            .map(|_| ())
            .map_err(map_sftp_error)
    }

    fn read(
        &mut self,
        handle: BackendHandle,
        offset: u64,
        buffer: &mut [u8],
    ) -> Result<usize, BackendError> {
        if buffer.is_empty() {
            return Ok(0);
        }
        let open = self.open_handle(handle)?;
        if !open.access.can_read() {
            return Err(BackendError::PermissionDenied);
        }
        let len = buffer.len().min(MAX_READ_PACKET) as u32;
        let data = match self
            .runtime
            .block_on(self.sftp.read(open.remote.clone(), offset, len))
        {
            Ok(data) => data,
            Err(SftpError::Status(status)) if status.status_code == StatusCode::Eof => {
                return Ok(0);
            }
            Err(error) => return Err(map_sftp_error(error)),
        };
        let count = data.data.len().min(buffer.len());
        buffer[..count].copy_from_slice(&data.data[..count]);
        Ok(count)
    }

    fn write(
        &mut self,
        handle: BackendHandle,
        offset: u64,
        buffer: &[u8],
    ) -> Result<usize, BackendError> {
        if buffer.is_empty() {
            return Ok(0);
        }
        let open = self.open_handle(handle)?;
        if !open.access.can_write() {
            return Err(BackendError::PermissionDenied);
        }
        let count = buffer.len().min(MAX_WRITE_PACKET);
        self.runtime
            .block_on(
                self.sftp
                    .write(open.remote.clone(), offset, buffer[..count].to_vec()),
            )
            .map_err(map_sftp_error)?;
        Ok(count)
    }

    fn metadata(&mut self, path: &str) -> Result<RemoteMetadata, BackendError> {
        // REALPATH checks the resolved target against the profile root; LSTAT
        // preserves the original path's symlink type for the caller.
        self.validate_existing_path(path)?;
        let attrs = self
            .runtime
            .block_on(self.sftp.lstat(path.to_owned()))
            .map_err(map_sftp_error)?;
        Ok(convert_metadata(attrs.attrs))
    }

    fn metadata_handle(
        &mut self,
        handle: BackendHandle,
    ) -> Result<RemoteMetadata, BackendError> {
        let open = self.open_handle(handle)?;
        let attrs = self
            .runtime
            .block_on(self.sftp.fstat(open.remote.clone()))
            .map_err(map_sftp_error)?;
        Ok(convert_metadata(attrs.attrs))
    }

    fn read_directory(&mut self, path: &str) -> Result<Vec<RemoteDirectoryEntry>, BackendError> {
        let canonical = self.canonical_path(path)?;
        let directory = self
            .runtime
            .block_on(self.sftp.opendir(canonical))
            .map_err(map_sftp_error)?;
        let mut entries = Vec::new();

        loop {
            match self
                .runtime
                .block_on(self.sftp.readdir(directory.handle.clone()))
            {
                Ok(page) => {
                    entries.extend(page.files.into_iter().map(|file| RemoteDirectoryEntry {
                        name: file.filename.to_string(),
                        metadata: convert_metadata(file.attrs),
                    }));
                }
                Err(SftpError::Status(status)) if status.status_code == StatusCode::Eof => break,
                Err(error) => {
                    let _ = self.runtime.block_on(self.sftp.close(directory.handle.clone()));
                    return Err(map_sftp_error(error));
                }
            }
        }

        self.runtime
            .block_on(self.sftp.close(directory.handle))
            .map_err(map_sftp_error)?;
        Ok(entries)
    }

    fn remove_file(&mut self, path: &str) -> Result<(), BackendError> {
        self.validate_existing_path(path)?;
        self.runtime
            .block_on(self.sftp.remove(path.to_owned()))
            .map(|_| ())
            .map_err(map_sftp_error)
    }

    fn create_directory(&mut self, path: &str) -> Result<(), BackendError> {
        if self.path_exists(path)? {
            return Err(BackendError::AlreadyExists);
        }
        let canonical = self.canonical_new_path(path)?;
        self.runtime
            .block_on(self.sftp.mkdir(canonical, FileAttributes::empty()))
            .map(|_| ())
            .map_err(map_sftp_error)
    }

    fn remove_directory(&mut self, path: &str) -> Result<(), BackendError> {
        let canonical = self.validate_existing_path(path)?;
        if canonical == self.remote_root {
            return Err(BackendError::PermissionDenied);
        }
        self.runtime
            .block_on(self.sftp.rmdir(path.to_owned()))
            .map(|_| ())
            .map_err(map_sftp_error)
    }

    fn rename(&mut self, from: &str, to: &str) -> Result<(), BackendError> {
        self.validate_existing_path(from)?;
        let destination_exists = self.path_exists(to)?;
        if destination_exists {
            return Err(BackendError::AlreadyExists);
        }
        let destination = self.canonical_new_path(to)?;
        self.runtime
            .block_on(self.sftp.rename(from.to_owned(), destination))
            .map(|_| ())
            .map_err(map_sftp_error)
    }

    fn set_len(&mut self, handle: BackendHandle, len: u64) -> Result<(), BackendError> {
        let open = self.open_handle(handle)?;
        self.runtime
            .block_on(self.sftp.fsetstat(
                open.remote.clone(),
                FileAttributes {
                    size: Some(len),
                    ..FileAttributes::default()
                },
            ))
            .map(|_| ())
            .map_err(map_sftp_error)
    }

    fn sync(&mut self, handle: BackendHandle) -> Result<(), BackendError> {
        if !self.fsync_supported {
            return Err(BackendError::Unsupported);
        }
        let open = self.open_handle(handle)?;
        self.runtime
            .block_on(self.sftp.fsync(open.remote.clone()))
            .map(|_| ())
            .map_err(map_sftp_error)
    }
}

fn convert_metadata(attrs: FileAttributes) -> RemoteMetadata {
    let kind = match attrs.file_type() {
        FileType::Dir => RemoteObjectKind::Directory,
        FileType::File => RemoteObjectKind::File,
        FileType::Symlink => RemoteObjectKind::Symlink,
        FileType::Other => RemoteObjectKind::Other,
    };
    RemoteMetadata {
        kind,
        size: attrs.size.unwrap_or(0),
        mode: attrs.permissions.unwrap_or(0),
    }
}

fn ensure_within_root(root: &str, candidate: &str) -> Result<(), BackendError> {
    let inside = if root == "/" {
        candidate.starts_with('/')
    } else {
        candidate == root
            || candidate
                .strip_prefix(root)
                .is_some_and(|suffix| suffix.starts_with('/'))
    };
    if inside {
        Ok(())
    } else {
        Err(BackendError::PermissionDenied)
    }
}

fn trace_event(message: &str) {
    if std::env::var_os("ORUN_SFTP_DEBUG").is_none() {
        return;
    }
    let line = format!("orun-sftp: {message}");
    eprintln!("{line}");
    #[cfg(target_os = "redox")]
    {
        use std::io::Write;
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open("/home/root/orun-sftp-daemon.log")
        {
            let _ = writeln!(file, "{line}");
        }
    }
}

fn debug_error(scope: &str, error: &dyn std::fmt::Debug) {
    if std::env::var_os("ORUN_SFTP_DEBUG").is_some() {
        trace_event(&format!("{scope} failed: {error:?}"));
    }
}

fn map_sftp_error(error: SftpError) -> BackendError {
    debug_error("SFTP request", &error);
    match error {
        SftpError::Timeout => BackendError::TimedOut,
        SftpError::Status(status) => match status.status_code {
            StatusCode::NoSuchFile => BackendError::NotFound,
            StatusCode::PermissionDenied => BackendError::PermissionDenied,
            StatusCode::OpUnsupported => BackendError::Unsupported,
            StatusCode::NoConnection | StatusCode::ConnectionLost => BackendError::Disconnected,
            StatusCode::Eof => BackendError::NotFound,
            StatusCode::Ok => BackendError::Other,
            StatusCode::Failure | StatusCode::BadMessage => BackendError::Other,
        },
        SftpError::Limited(_) => BackendError::InvalidInput,
        SftpError::IO(_) | SftpError::UnexpectedPacket | SftpError::UnexpectedBehavior(_) => {
            BackendError::Disconnected
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires the dedicated live OpenSSH acceptance harness"]
    fn openssh_server_exercises_live_sftp_operations_when_configured() {
        let host = std::env::var("ORUN_SFTP_TEST_HOST").expect("SFTP test host");
        let port = std::env::var("ORUN_SFTP_TEST_PORT")
            .expect("SFTP test port")
            .parse()
            .expect("valid SFTP test port");
        let username = std::env::var("ORUN_SFTP_TEST_USERNAME").expect("SFTP test username");
        let password = std::env::var("ORUN_SFTP_TEST_PASSWORD").expect("SFTP test password");
        let host_key_openssh =
            std::env::var("ORUN_SFTP_TEST_HOST_KEY").expect("pinned SFTP host key");

        let mut backend = RusshBackend::connect(ConnectionConfig {
            host,
            port,
            username,
            password,
            host_key_openssh,
            remote_root: "/home/runner".to_owned(),
            connect_timeout: Duration::from_secs(10),
            request_timeout: Duration::from_secs(15),
        })
        .expect("connect to the pinned OpenSSH SFTP test server");

        let entries = backend.read_directory("/home/runner").unwrap();
        assert!(entries.iter().any(|entry| entry.name.ends_with("from-host.txt")), "unexpected SFTP directory entries: {entries:?}");
        assert_eq!(backend.metadata("/home/runner/from-host.txt").unwrap().kind, RemoteObjectKind::File);

        let outside = backend.metadata("/home/runner/outside-link");
        assert_eq!(outside, Err(BackendError::PermissionDenied));

        let dangling = backend.metadata("/home/runner/dangling-link").unwrap();
        assert_eq!(dangling.kind, RemoteObjectKind::Symlink);

        let source = backend
            .open(
                "/home/runner/from-host.txt",
                AccessMode::ReadOnly,
                OpenOptions::default(),
            )
            .unwrap();
        let mut contents = [0u8; 64];
        let count = backend.read(source, 0, &mut contents).unwrap();
        assert_eq!(&contents[..count], b"ORUN_FROM_HOST\n");
        backend.close(source).unwrap();

        let unique = format!(
            "/home/runner/orun-live-sftp-{}-{}.txt",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let handle = backend
            .open(
                &unique,
                AccessMode::ReadWrite,
                OpenOptions {
                    create: true,
                    exclusive: true,
                    truncate: false,
                    append: false,
                },
            )
            .unwrap();
        assert_eq!(backend.write(handle, 0, b"ORUN_LIVE_BACKEND").unwrap(), 17);
        backend.close(handle).unwrap();

        let renamed = format!("{unique}.renamed");
        backend.rename(&unique, &renamed).unwrap();
        let handle = backend
            .open(&renamed, AccessMode::ReadOnly, OpenOptions::default())
            .unwrap();
        let mut written = [0u8; 32];
        let count = backend.read(handle, 0, &mut written).unwrap();
        assert_eq!(&written[..count], b"ORUN_LIVE_BACKEND");
        backend.close(handle).unwrap();
        backend.remove_file(&renamed).unwrap();
        assert_eq!(backend.metadata(&renamed), Err(BackendError::NotFound));
    }


    #[test]
    #[ignore = "requires the dedicated live OpenSSH acceptance harness"]
    fn openssh_rejects_a_mismatched_pinned_host_key() {
        let config = ConnectionConfig {
            host: std::env::var("ORUN_SFTP_TEST_HOST").expect("SFTP test host"),
            port: std::env::var("ORUN_SFTP_TEST_PORT").expect("SFTP test port").parse().expect("valid port"),
            username: std::env::var("ORUN_SFTP_TEST_USERNAME").expect("SFTP test username"),
            password: std::env::var("ORUN_SFTP_TEST_PASSWORD").expect("SFTP test password"),
            host_key_openssh: std::env::var("ORUN_SFTP_TEST_WRONG_HOST_KEY").expect("wrong pinned host key"),
            remote_root: "/home/runner".to_owned(),
            connect_timeout: Duration::from_secs(10),
            request_timeout: Duration::from_secs(15),
        };
        assert!(RusshBackend::connect(config).is_err(), "a mismatched host key must fail closed");
    }

    #[test]
    #[ignore = "requires the dedicated live OpenSSH acceptance harness"]
    fn openssh_rejects_an_incorrect_password() {
        let config = ConnectionConfig {
            host: std::env::var("ORUN_SFTP_TEST_HOST").expect("SFTP test host"),
            port: std::env::var("ORUN_SFTP_TEST_PORT").expect("SFTP test port").parse().expect("valid port"),
            username: std::env::var("ORUN_SFTP_TEST_USERNAME").expect("SFTP test username"),
            password: "orun-deliberately-incorrect-password".to_owned(),
            host_key_openssh: std::env::var("ORUN_SFTP_TEST_HOST_KEY").expect("pinned host key"),
            remote_root: "/home/runner".to_owned(),
            connect_timeout: Duration::from_secs(10),
            request_timeout: Duration::from_secs(15),
        };
        assert_eq!(RusshBackend::connect(config).err(), Some(BackendError::PermissionDenied));
    }

    #[test]
    fn remote_root_check_uses_component_boundaries() {
        assert!(ensure_within_root("/srv/root", "/srv/root").is_ok());
        assert!(ensure_within_root("/srv/root", "/srv/root/file").is_ok());
        assert_eq!(
            ensure_within_root("/srv/root", "/srv/rooted/file"),
            Err(BackendError::PermissionDenied)
        );
        assert_eq!(
            ensure_within_root("/srv/root", "/etc/passwd"),
            Err(BackendError::PermissionDenied)
        );
        assert!(ensure_within_root("/", "/etc/passwd").is_ok());
    }
}
