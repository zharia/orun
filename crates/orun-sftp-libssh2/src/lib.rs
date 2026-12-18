//! Blocking libssh2 implementation of Ọ̀run's transport-neutral SFTP contract.
//!
//! This backend deliberately uses the synchronous ssh2 API. No Tokio runtime,
//! async executor, or Russh session driver is involved.

use std::{
    collections::HashMap,
    io::{Read, Seek, SeekFrom, Write},
    net::{TcpStream, ToSocketAddrs},
    os::fd::RawFd,
    path::Path,
    thread,
    time::{Duration, Instant},
};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use orun_sftp_core::{
    AccessMode, BackendError, BackendHandle, OpenOptions, RemoteDirectoryEntry, RemoteFileSystem,
    RemoteMetadata, RemoteObjectKind,
};
use ssh2::{
    Error as SshError, ErrorCode, File as SftpFile, FileStat, FileType, OpenFlags, OpenType,
    RenameFlags, Session, Sftp, TraceFlags,
};

const MAX_READ_PACKET: usize = 32 * 1024;
const MAX_WRITE_PACKET: usize = 32 * 1024;
fn set_socket_nonblocking(fd: RawFd, nonblocking: bool) -> std::io::Result<()> {
    let flags = unsafe { libc::fcntl(fd, libc::F_GETFL) };
    if flags < 0 {
        return Err(std::io::Error::last_os_error());
    }
    let updated = if nonblocking {
        flags | libc::O_NONBLOCK
    } else {
        flags & !libc::O_NONBLOCK
    };
    if unsafe { libc::fcntl(fd, libc::F_SETFL, updated) } < 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

/// Drive the SSH handshake through the Redox nonblocking TCP readiness path.
fn handshake_nonblocking(
    session: &mut Session,
    socket_fd: RawFd,
    timeout: Duration,
    diagnostic: &mut impl FnMut(&str),
) -> Result<(), BackendError> {
    // Apply O_NONBLOCK after attaching the stream and changing libssh2 API
    // mode. This makes the physical descriptor state explicit on Redox.
    session.set_blocking(false);
    set_socket_nonblocking(socket_fd, true).map_err(|error| {
        diagnostic(&format!(
            "could not enforce nonblocking mode after attaching libssh2 stream: {error}"
        ));
        map_io_error(error)
    })?;
    let flags = unsafe { libc::fcntl(socket_fd, libc::F_GETFL) };
    if flags < 0 {
        let error = std::io::Error::last_os_error();
        diagnostic(&format!("could not verify libssh2 socket flags: {error}"));
        return Err(map_io_error(error));
    }
    if flags & libc::O_NONBLOCK == 0 {
        diagnostic(&format!(
            "libssh2 socket remained blocking after mode setup: flags=0x{flags:x}"
        ));
        return Err(BackendError::Disconnected);
    }
    diagnostic(&format!(
        "libssh2 socket confirmed nonblocking after attach: fd={socket_fd}, flags=0x{flags:x}"
    ));
    let started = Instant::now();
    let mut first_attempt = true;
    loop {
        if first_attempt {
            diagnostic("entering first libssh2 SSH handshake call");
        }
        let handshake_result = session.handshake();
        if first_attempt {
            diagnostic("first libssh2 SSH handshake call returned");
            first_attempt = false;
        }
        match handshake_result {
            Ok(()) => {
                diagnostic("libssh2 SSH handshake completed in nonblocking mode");
                return Ok(());
            }
            Err(error) if error.code() == ErrorCode::Session(-37) => {
                if started.elapsed() >= timeout {
                    let directions = session.block_directions();
                    diagnostic(&format!(
                        "libssh2 SSH handshake timed out in nonblocking mode; blocked_directions={directions:?}"
                    ));
                    return Err(BackendError::TimedOut);
                }
                thread::sleep(Duration::from_millis(2));
            }
            Err(error) => {
                let directions = session.block_directions();
                diagnostic(&format!(
                    "libssh2 SSH handshake failed: code={:?}, message={}, blocked_directions={directions:?}",
                    error.code(),
                    error.message()
                ));
                return Err(map_ssh_error(error));
            }
        }
    }
}

pub struct ConnectionConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    /// A complete OpenSSH public-key line pinned to this profile and host.
    pub host_key_openssh: String,
    /// Absolute remote directory to expose through this profile.
    pub remote_root: String,
    pub connect_timeout: Duration,
    pub request_timeout: Duration,
}

struct OpenHandle {
    file: SftpFile,
    access: AccessMode,
    append: bool,
}

/// Field order is intentional: open file handles are dropped before SFTP,
/// and SFTP is dropped before the SSH session.
pub struct Libssh2Backend {
    handles: HashMap<u64, OpenHandle>,
    sftp: Sftp,
    _session: Session,
    remote_root: String,
    next_handle: Option<u64>,
}

impl Libssh2Backend {
    pub fn connect(config: ConnectionConfig) -> Result<Self, BackendError> {
        Self::connect_with_diagnostic(config, |_| {})
    }

    /// Connect while forwarding stage-specific transport diagnostics to the caller.
    pub fn connect_with_diagnostic(
        config: ConnectionConfig,
        mut diagnostic: impl FnMut(&str),
    ) -> Result<Self, BackendError> {
        let (expected_type, expected_blob) = parse_openssh_host_key(&config.host_key_openssh)?;

        let timeout = config.connect_timeout;
        let address = format!("{}:{}", config.host, config.port);
        let mut last_error = None;
        let mut tcp = None;
        let sockets = address.to_socket_addrs().map_err(|error| {
            diagnostic(&format!(
                "libssh2 address resolution failed for {address}: {error}"
            ));
            BackendError::Disconnected
        })?;
        for socket in sockets {
            match TcpStream::connect_timeout(&socket, timeout) {
                Ok(stream) => {
                    tcp = Some(stream);
                    break;
                }
                Err(error) => {
                    diagnostic(&format!("libssh2 TCP connect to {socket} failed: {error}"));
                    last_error = Some(error);
                }
            }
        }
        let tcp = tcp.ok_or_else(|| {
            if let Some(error) = &last_error {
                diagnostic(&format!(
                    "libssh2 could not establish TCP connection: {error}"
                ));
                map_io_error(error.kind().into())
            } else {
                diagnostic("libssh2 could not establish TCP connection: no resolved addresses");
                BackendError::Disconnected
            }
        })?;
        let _ = tcp.set_nodelay(true);
        // Preserve the descriptor while transferring the stream into libssh2;
        // handshake_nonblocking applies O_NONBLOCK after stream attachment.
        let tcp_fd = std::os::fd::AsRawFd::as_raw_fd(&tcp);
        let mut session = Session::new().map_err(map_ssh_error)?;
        if std::env::var_os("ORUN_SFTP_DEBUG").is_some() {
            session.trace(
                TraceFlags::CONN
                    | TraceFlags::ERROR
                    | TraceFlags::KEX
                    | TraceFlags::SOCKET
                    | TraceFlags::TRANS,
            );
            diagnostic("libssh2 detailed connection, socket, transport and KEX trace enabled");
        }
        session.set_timeout(duration_millis(timeout));
        session.set_tcp_stream(tcp);
        handshake_nonblocking(&mut session, tcp_fd, timeout, &mut diagnostic)?;

        // libssh2_session_set_blocking changes libssh2's API mode, not the
        // descriptor's O_NONBLOCK bit. Redox's socket scheme does not reliably
        // satisfy libssh2's internal readiness wait for subsequent SFTP writes,
        // so restore the physical descriptor to blocking mode on Redox only.
        // Keep the established host behavior unchanged: host libssh2 correctly
        // drives readiness while the physical socket remains nonblocking.
        #[cfg(target_os = "redox")]
        {
            set_socket_nonblocking(tcp_fd, false).map_err(|error| {
                diagnostic(&format!(
                    "could not restore blocking mode after SSH handshake: {error}"
                ));
                map_io_error(error)
            })?;
            let socket_flags = unsafe { libc::fcntl(tcp_fd, libc::F_GETFL) };
            if socket_flags < 0 {
                let error = std::io::Error::last_os_error();
                diagnostic(&format!("could not verify blocking socket mode: {error}"));
                return Err(map_io_error(error));
            }
            if socket_flags & libc::O_NONBLOCK != 0 {
                diagnostic(&format!(
                    "libssh2 socket remained nonblocking after handshake: flags=0x{socket_flags:x}"
                ));
                return Err(BackendError::Disconnected);
            }
            diagnostic(&format!(
                "Redox libssh2 socket restored to blocking mode after handshake: fd={tcp_fd}, flags=0x{socket_flags:x}"
            ));
        }
        session.set_blocking(true);

        // Compare the complete SSH wire-format public-key blob. A fingerprint
        // comparison would introduce a second encoding and parsing boundary.
        let (presented_blob, _) = session.host_key().ok_or(BackendError::Disconnected)?;
        if presented_blob != expected_blob.as_slice()
            || ssh_wire_key_type(presented_blob) != Some(expected_type.as_str())
            || expected_type.contains("-cert-v01@openssh.com")
        {
            diagnostic("libssh2 host-key verification rejected the presented key");
            return Err(BackendError::Disconnected);
        }

        session
            .userauth_password(&config.username, &config.password)
            .map_err(|error| {
                diagnostic(&format!(
                    "libssh2 password authentication failed: code={:?}, message={}",
                    error.code(),
                    error.message()
                ));
                map_ssh_error(error)
            })?;
        if !session.authenticated() {
            return Err(BackendError::PermissionDenied);
        }

        session.set_timeout(duration_millis(config.request_timeout));
        let sftp = session.sftp().map_err(|error| {
            diagnostic(&format!(
                "libssh2 SFTP subsystem initialization failed: code={:?}, message={}",
                error.code(),
                error.message()
            ));
            map_ssh_error(error)
        })?;
        let remote_root = sftp
            .realpath(Path::new(&config.remote_root))
            .map_err(|error| {
                diagnostic(&format!(
                    "libssh2 remote-root REALPATH failed: code={:?}, message={}",
                    error.code(),
                    error.message()
                ));
                map_ssh_error(error)
            })?
            .to_str()
            .filter(|path| path.starts_with('/'))
            .ok_or(BackendError::InvalidInput)?
            .to_owned();

        Ok(Self {
            handles: HashMap::new(),
            sftp,
            _session: session,
            remote_root,
            next_handle: Some(1),
        })
    }

    fn canonical_path(&self, path: &str) -> Result<String, BackendError> {
        let canonical = self
            .sftp
            .realpath(Path::new(path))
            .map_err(map_ssh_error)?
            .to_str()
            .ok_or(BackendError::InvalidInput)?
            .to_owned();
        ensure_within_root(&self.remote_root, &canonical)?;
        Ok(canonical)
    }

    fn path_exists(&self, path: &str) -> Result<bool, BackendError> {
        match self.sftp.lstat(Path::new(path)) {
            Ok(_) => Ok(true),
            Err(error) if is_status(&error, 2) || is_status(&error, 10) => Ok(false),
            Err(error) => Err(map_ssh_error(error)),
        }
    }

    fn canonical_new_path(&self, path: &str) -> Result<String, BackendError> {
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

    fn validate_existing_path(&self, path: &str) -> Result<String, BackendError> {
        match self.canonical_path(path) {
            Ok(canonical) => Ok(canonical),
            // REALPATH cannot resolve a dangling symlink. Its canonical parent
            // still confines the directory entry for lstat/unlink/rename.
            Err(BackendError::NotFound) => self.canonical_new_path(path),
            Err(error) => Err(error),
        }
    }

    fn insert_handle(
        &mut self,
        file: SftpFile,
        access: AccessMode,
        append: bool,
    ) -> Result<BackendHandle, BackendError> {
        let id = self.next_handle.ok_or(BackendError::Other)?;
        self.next_handle = id.checked_add(1);
        self.handles.insert(
            id,
            OpenHandle {
                file,
                access,
                append,
            },
        );
        Ok(BackendHandle(id))
    }

    fn handle_mut(&mut self, handle: BackendHandle) -> Result<&mut OpenHandle, BackendError> {
        self.handles
            .get_mut(&handle.0)
            .ok_or(BackendError::InvalidHandle)
    }
}

impl RemoteFileSystem for Libssh2Backend {
    fn open(
        &mut self,
        path: &str,
        access: AccessMode,
        options: OpenOptions,
    ) -> Result<BackendHandle, BackendError> {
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
            flags |= OpenFlags::EXCLUSIVE;
        }
        // TRUNCATE has no effect for a newly created file. Avoid sending
        // CREATE|TRUNCATE together to SFTP servers that reject that redundant
        // combination; existing files still receive the requested truncate.
        if options.truncate && exists {
            flags |= OpenFlags::TRUNCATE;
        }
        if options.append {
            if !access.can_write() {
                return Err(BackendError::PermissionDenied);
            }
            flags |= OpenFlags::APPEND;
        }

        let file = match self
            .sftp
            .open_mode(Path::new(&canonical), flags, 0o644, OpenType::File)
        {
            Ok(file) => file,
            Err(error) => {
                eprintln!(
                    "orun-sftp-libssh2: SFTP OPEN failed path={canonical:?} flags={flags:?} create={} exclusive={} truncate={} append={} code={:?} message={}",
                    options.create,
                    options.exclusive,
                    options.truncate,
                    options.append,
                    error.code(),
                    error.message()
                );
                return Err(map_ssh_error(error));
            }
        };
        self.insert_handle(file, access, options.append)
    }

    fn close(&mut self, handle: BackendHandle) -> Result<(), BackendError> {
        self.handles
            .remove(&handle.0)
            .map(|_| ())
            .ok_or(BackendError::InvalidHandle)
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
        let open = self.handle_mut(handle)?;
        if !open.access.can_read() {
            return Err(BackendError::PermissionDenied);
        }
        open.file
            .seek(SeekFrom::Start(offset))
            .map_err(map_io_error)?;
        let count = buffer.len().min(MAX_READ_PACKET);
        open.file.read(&mut buffer[..count]).map_err(map_io_error)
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
        let open = self.handle_mut(handle)?;
        if !open.access.can_write() {
            return Err(BackendError::PermissionDenied);
        }
        // With SFTP APPEND set, the server selects EOF regardless of the
        // client offset. Otherwise use the caller's explicit byte offset.
        if !open.append {
            open.file
                .seek(SeekFrom::Start(offset))
                .map_err(map_io_error)?;
        }
        open.file
            .write(&buffer[..buffer.len().min(MAX_WRITE_PACKET)])
            .map_err(map_io_error)
    }

    fn metadata(&mut self, path: &str) -> Result<RemoteMetadata, BackendError> {
        // Preserve the profile-root confinement check even though lstat does
        // not follow the final component. This is the established public
        // metadata contract for paths supplied by the scheme.
        self.validate_existing_path(path)?;
        let attrs = self.sftp.lstat(Path::new(path)).map_err(map_ssh_error)?;
        Ok(convert_metadata(attrs))
    }

    fn metadata_nofollow(&mut self, path: &str) -> Result<RemoteMetadata, BackendError> {
        // O_PATH | O_NOFOLLOW must describe the link itself without following
        // its final target. Canonicalise the parent to keep intermediate
        // components confined to the profile root.
        let canonical = if path == self.remote_root {
            self.remote_root.clone()
        } else {
            self.canonical_new_path(path)?
        };
        let attrs = self
            .sftp
            .lstat(Path::new(&canonical))
            .map_err(map_ssh_error)?;
        Ok(convert_metadata(attrs))
    }

    fn metadata_follow(&mut self, path: &str) -> Result<RemoteMetadata, BackendError> {
        let canonical = self.canonical_path(path)?;
        let attrs = self
            .sftp
            .stat(Path::new(&canonical))
            .map_err(map_ssh_error)?;
        Ok(convert_metadata(attrs))
    }

    fn metadata_handle(&mut self, handle: BackendHandle) -> Result<RemoteMetadata, BackendError> {
        let open = self.handle_mut(handle)?;
        let attrs = open.file.stat().map_err(map_ssh_error)?;
        Ok(convert_metadata(attrs))
    }

    fn read_directory(&mut self, path: &str) -> Result<Vec<RemoteDirectoryEntry>, BackendError> {
        let canonical = self.canonical_path(path)?;
        let entries = self
            .sftp
            .readdir(Path::new(&canonical))
            .map_err(map_ssh_error)?;
        entries
            .into_iter()
            .map(|(path, attrs)| {
                let name = path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .ok_or(BackendError::InvalidInput)?
                    .to_owned();
                Ok(RemoteDirectoryEntry {
                    name,
                    metadata: convert_metadata(attrs),
                })
            })
            .collect()
    }

    fn remove_file(&mut self, path: &str) -> Result<(), BackendError> {
        self.validate_existing_path(path)?;
        self.sftp.unlink(Path::new(path)).map_err(map_ssh_error)
    }

    fn create_directory(&mut self, path: &str) -> Result<(), BackendError> {
        if self.path_exists(path)? {
            return Err(BackendError::AlreadyExists);
        }
        let canonical = self.canonical_new_path(path)?;
        self.sftp
            .mkdir(Path::new(&canonical), 0o755)
            .map_err(map_ssh_error)
    }

    fn remove_directory(&mut self, path: &str) -> Result<(), BackendError> {
        let canonical = self.validate_existing_path(path)?;
        if canonical == self.remote_root {
            return Err(BackendError::PermissionDenied);
        }
        self.sftp.rmdir(Path::new(path)).map_err(map_ssh_error)
    }

    fn rename(&mut self, from: &str, to: &str) -> Result<(), BackendError> {
        self.validate_existing_path(from)?;
        if self.path_exists(to)? {
            return Err(BackendError::AlreadyExists);
        }
        let destination = self.canonical_new_path(to)?;
        self.sftp
            .rename(
                Path::new(from),
                Path::new(&destination),
                Some(RenameFlags::empty()),
            )
            .map_err(map_ssh_error)
    }

    fn set_len(&mut self, handle: BackendHandle, len: u64) -> Result<(), BackendError> {
        let open = self.handle_mut(handle)?;
        open.file
            .setstat(FileStat {
                size: Some(len),
                uid: None,
                gid: None,
                perm: None,
                atime: None,
                mtime: None,
            })
            .map_err(map_ssh_error)
    }

    fn sync(&mut self, handle: BackendHandle) -> Result<(), BackendError> {
        let open = self.handle_mut(handle)?;
        open.file.fsync().map_err(map_ssh_error)
    }
}

fn parse_openssh_host_key(line: &str) -> Result<(String, Vec<u8>), BackendError> {
    let mut fields = line.split_whitespace();
    let key_type = fields.next().ok_or(BackendError::InvalidInput)?;
    let encoded = fields.next().ok_or(BackendError::InvalidInput)?;
    if key_type.contains("-cert-v01@openssh.com") {
        return Err(BackendError::InvalidInput);
    }
    let blob = STANDARD
        .decode(encoded)
        .map_err(|_| BackendError::InvalidInput)?;
    if ssh_wire_key_type(&blob) != Some(key_type) {
        return Err(BackendError::InvalidInput);
    }
    Ok((key_type.to_owned(), blob))
}

fn ssh_wire_key_type(blob: &[u8]) -> Option<&str> {
    let length = u32::from_be_bytes(blob.get(..4)?.try_into().ok()?) as usize;
    let end = 4usize.checked_add(length)?;
    std::str::from_utf8(blob.get(4..end)?).ok()
}

fn convert_metadata(attrs: FileStat) -> RemoteMetadata {
    let kind = match attrs.file_type() {
        FileType::Directory => RemoteObjectKind::Directory,
        FileType::RegularFile => RemoteObjectKind::File,
        FileType::Symlink => RemoteObjectKind::Symlink,
        _ => RemoteObjectKind::Other,
    };
    RemoteMetadata {
        kind,
        size: attrs.size.unwrap_or(0),
        mode: attrs.perm.unwrap_or(0),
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

fn duration_millis(duration: Duration) -> u32 {
    duration.as_millis().clamp(1, u32::MAX as u128) as u32
}

fn is_status(error: &SshError, status: i32) -> bool {
    matches!(error.code(), ErrorCode::SFTP(code) if code == status)
}

fn map_ssh_error(error: SshError) -> BackendError {
    match error.code() {
        ErrorCode::SFTP(2) | ErrorCode::SFTP(10) => BackendError::NotFound,
        ErrorCode::SFTP(3) => BackendError::PermissionDenied,
        ErrorCode::SFTP(8) => BackendError::Unsupported,
        ErrorCode::SFTP(11) => BackendError::AlreadyExists,
        ErrorCode::SFTP(14) => BackendError::NoSpace,
        ErrorCode::SFTP(19) => BackendError::NotDirectory,
        ErrorCode::Session(_) if error.message().to_ascii_lowercase().contains("timeout") => {
            BackendError::TimedOut
        }
        ErrorCode::Session(_)
            if error
                .message()
                .to_ascii_lowercase()
                .contains("authentication failed") =>
        {
            BackendError::PermissionDenied
        }
        ErrorCode::SFTP(_) => BackendError::Other,
        ErrorCode::Session(_) => BackendError::Disconnected,
    }
}

fn map_io_error(error: std::io::Error) -> BackendError {
    match error.kind() {
        std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock => BackendError::TimedOut,
        std::io::ErrorKind::NotFound => BackendError::NotFound,
        std::io::ErrorKind::PermissionDenied => BackendError::PermissionDenied,
        std::io::ErrorKind::AlreadyExists => BackendError::AlreadyExists,
        _ => BackendError::Disconnected,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn root_check_uses_component_boundaries() {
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

    #[test]
    fn host_key_pin_preserves_the_complete_openssh_wire_blob() {
        let algorithm = b"ssh-ed25519";
        let mut blob = Vec::new();
        blob.extend_from_slice(&(algorithm.len() as u32).to_be_bytes());
        blob.extend_from_slice(algorithm);
        blob.extend_from_slice(&32u32.to_be_bytes());
        blob.extend_from_slice(&[0x5a; 32]);
        let key = format!("ssh-ed25519 {} fixture-comment", STANDARD.encode(&blob));

        let (key_type, parsed_blob) = parse_openssh_host_key(&key).unwrap();
        assert_eq!(key_type, "ssh-ed25519");
        assert_eq!(parsed_blob, blob);
    }

    #[test]
    fn rejects_certificate_pins() {
        assert!(parse_openssh_host_key("ssh-ed25519-cert-v01@openssh.com AAAA comment").is_err());
    }
}
