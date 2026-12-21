//! Synchronous libssh2 implementation of Ọ̀run's transport-neutral SFTP contract.
//!
//! Redox keeps the SSH socket nonblocking and drives libssh2's native EAGAIN
//! state machines with bounded retries. No Tokio runtime, async executor, or
//! Russh session driver is involved.
use base64::{Engine as _, engine::general_purpose::STANDARD};
use orun_sftp_core::{
    AccessMode, BackendError, BackendHandle, OpenOptions, RemoteDirectoryEntry, RemoteFileSystem,
    RemoteMetadata, RemoteObjectKind,
};
use ssh2::{
    Channel, Error as SshError, ErrorCode, File as SftpFile, FileStat, FileType, HashType, HostKeyType, OpenFlags,
    OpenType, RenameFlags, Session, Sftp, TraceFlags,
};
use std::{
    collections::HashMap,
    io::{self, Read, Seek, SeekFrom, Write},
    net::{TcpStream, ToSocketAddrs},
    os::fd::RawFd,
    path::Path,
    thread,
    time::{Duration, Instant},
};
const MAX_READ_PACKET: usize = 32 * 1024;
const MAX_WRITE_PACKET: usize = 32 * 1024;
const LIBSSH2_ERROR_EAGAIN: i32 = -37;
const LIBSSH2_ERROR_TIMEOUT: i32 = -30;
const LIBSSH2_ERROR_FILE: i32 = -16;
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
/// Retry one libssh2 operation without entering libssh2's internal readiness wait.
/// Redox's socket scheme can wake blocked syscalls, but libssh2's select/poll wait
/// does not reliably observe that readiness. Repeating the same native operation
/// after a short yield advances libssh2's nonblocking state machine.
fn retry_ssh<T>(
    timeout: Duration,
    mut operation: impl FnMut() -> Result<T, SshError>,
) -> Result<T, SshError> {
    let started = Instant::now();
    loop {
        match operation() {
            Err(error) if error.code() == ErrorCode::Session(LIBSSH2_ERROR_EAGAIN) => {
                if started.elapsed() >= timeout {
                    return Err(SshError::new(
                        ErrorCode::Session(LIBSSH2_ERROR_TIMEOUT),
                        "SFTP request timeout",
                    ));
                }
                thread::sleep(Duration::from_millis(2));
            }
            result => return result,
        }
    }
}
fn retry_io<T>(timeout: Duration, mut operation: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    let started = Instant::now();
    loop {
        match operation() {
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                ) =>
            {
                if started.elapsed() >= timeout {
                    return Err(io::Error::new(
                        io::ErrorKind::TimedOut,
                        "SFTP request timed out",
                    ));
                }
                thread::sleep(Duration::from_millis(2));
            }
            result => return result,
        }
    }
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
    session: Session,
    remote_root: String,
    next_handle: Option<u64>,
    request_timeout: Duration,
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
                    | TraceFlags::AUTH
                    | TraceFlags::KEX
                    | TraceFlags::SFTP
                    | TraceFlags::SOCKET
                    | TraceFlags::TRANS,
            );
            diagnostic(
                "libssh2 detailed connection, authentication, SFTP, socket, transport and KEX trace enabled",
            );
        }
        session.set_timeout(duration_millis(timeout));
        session.set_tcp_stream(tcp);
        handshake_nonblocking(&mut session, tcp_fd, timeout, &mut diagnostic)?;
        // Redox must remain nonblocking after the handshake. libssh2's internal
        // readiness wait does not reliably observe Redox socket-scheme wakeups;
        // all later calls are therefore driven through retry_ssh/retry_io.
        #[cfg(target_os = "redox")]
        diagnostic(
            "Redox libssh2 session remains nonblocking; SFTP operations use bounded EAGAIN retries",
        );
        #[cfg(not(target_os = "redox"))]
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
        session.set_timeout(duration_millis(config.request_timeout));
        retry_ssh(config.request_timeout, || {
            session.userauth_password(&config.username, &config.password)
        })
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
        diagnostic("libssh2 password authentication completed");
        diagnostic("entering libssh2 SFTP subsystem initialization");
        let sftp = retry_ssh(config.request_timeout, || session.sftp()).map_err(|error| {
            diagnostic(&format!(
                "libssh2 SFTP subsystem initialization failed: code={:?}, message={}",
                error.code(),
                error.message()
            ));
            map_ssh_error(error)
        })?;
        diagnostic("libssh2 SFTP subsystem initialized");
        let remote_root = retry_ssh(config.request_timeout, || {
            sftp.realpath(Path::new(&config.remote_root))
        })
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
            session,
            remote_root,
            next_handle: Some(1),
            request_timeout: config.request_timeout,
        })
    }
    fn posix_rename(&self, source: &str, destination: &str) -> Result<(), BackendError> {
        // SFTP v3 (the version OpenSSH negotiates) does not transmit the
        // RENAME_OVERWRITE flag in SSH_FXP_RENAME. Use OpenSSH's explicit
        // posix-rename extension for atomic replacement instead.
        let mut channel = retry_ssh(self.request_timeout, || self.session.channel_session())
            .map_err(map_ssh_error)?;
        let result = (|| {
            retry_ssh(self.request_timeout, || channel.subsystem("sftp")).map_err(map_ssh_error)?;

            let mut init = vec![1u8]; // SSH_FXP_INIT
            init.extend_from_slice(&3u32.to_be_bytes());
            write_sftp_packet(self.request_timeout, &mut channel, &init)?;
            let version = read_sftp_packet(self.request_timeout, &mut channel)?;
            if version.first() != Some(&2) || version.len() < 5 {
                return Err(BackendError::Unsupported);
            }

            let mut request = vec![200u8]; // SSH_FXP_EXTENDED
            request.extend_from_slice(&1u32.to_be_bytes());
            append_sftp_string(&mut request, b"posix-rename@openssh.com")?;
            append_sftp_string(&mut request, source.as_bytes())?;
            append_sftp_string(&mut request, destination.as_bytes())?;
            write_sftp_packet(self.request_timeout, &mut channel, &request)?;

            let response = read_sftp_packet(self.request_timeout, &mut channel)?;
            if response.len() < 9
                || response[0] != 101 // SSH_FXP_STATUS
                || u32::from_be_bytes(response[1..5].try_into().unwrap()) != 1
            {
                return Err(BackendError::Other);
            }
            let status = u32::from_be_bytes(response[5..9].try_into().unwrap());
            match status {
                0 => Ok(()),
                2 | 10 => Err(BackendError::NotFound),
                3 => Err(BackendError::PermissionDenied),
                8 => Err(BackendError::Unsupported),
                9 => Err(BackendError::InvalidHandle),
                11 => Err(BackendError::AlreadyExists),
                _ => Err(BackendError::Other),
            }
        })();
        let _ = retry_ssh(self.request_timeout, || channel.close());
        let _ = retry_ssh(self.request_timeout, || channel.wait_close());
        result
    }

    fn canonical_path(&self, path: &str) -> Result<String, BackendError> {
        let canonical = retry_ssh(self.request_timeout, || self.sftp.realpath(Path::new(path)))
            .map_err(|error| {
                if std::env::var_os("ORUN_SFTP_DEBUG").is_some() {
                    eprintln!(
                        "orun-sftp-libssh2: REALPATH failed path={path:?} code={:?} message={}",
                        error.code(),
                        error.message()
                    );
                }
                map_ssh_error(error)
            })?
            .to_str()
            .ok_or(BackendError::InvalidInput)?
            .to_owned();
        if std::env::var_os("ORUN_SFTP_DEBUG").is_some() {
            eprintln!(
                "orun-sftp-libssh2: REALPATH path={path:?} canonical={canonical:?} root={:?}",
                self.remote_root
            );
        }
        ensure_within_root(&self.remote_root, &canonical).map_err(|error| {
            if std::env::var_os("ORUN_SFTP_DEBUG").is_some() {
                eprintln!(
                    "orun-sftp-libssh2: REALPATH rejected path={path:?} canonical={canonical:?} root={:?} error={error:?}",
                    self.remote_root
                );
            }
            error
        })?;
        Ok(canonical)
    }
    fn path_exists(&self, path: &str) -> Result<bool, BackendError> {
        match retry_ssh(self.request_timeout, || self.sftp.lstat(Path::new(path))) {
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
            // still confines the directory entry for lstat and metadata.
            Err(BackendError::NotFound) => self.canonical_new_path(path),
            Err(error) => Err(error),
        }
    }
    fn canonical_entry_path(&self, path: &str) -> Result<String, BackendError> {
        // Mutation operations act on the directory entry itself. Canonicalise
        // the parent, not the final component, so a symlink is renamed/unlinked
        // as a link rather than following it to its target.
        if path == self.remote_root {
            return Ok(self.remote_root.clone());
        }
        let canonical = self.canonical_new_path(path)?;
        if self.path_exists(&canonical)? {
            Ok(canonical)
        } else {
            Err(BackendError::NotFound)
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
        let file = retry_ssh(self.request_timeout, || {
            self.sftp
                .open_mode(
                    Path::new(&canonical),
                    flags,
                    (options.mode & 0o7777) as i32,
                    OpenType::File,
                )
        })
        .map_err(|error| {
            eprintln!(
                "orun-sftp-libssh2: SFTP OPEN failed path={canonical:?} flags={flags:?} create={} exclusive={} truncate={} append={} code={:?} message={}",
                options.create,
                options.exclusive,
                options.truncate,
                options.append,
                error.code(),
                error.message()
            );
            map_ssh_error(error)
        })?;
        self.insert_handle(file, access, options.append)
    }
    fn close(&mut self, handle: BackendHandle) -> Result<(), BackendError> {
        let mut open = self
            .handles
            .remove(&handle.0)
            .ok_or(BackendError::InvalidHandle)?;
        let result = retry_ssh(self.request_timeout, || open.file.close());
        if matches!(
            &result,
            Err(error) if error.code() == ErrorCode::Session(LIBSSH2_ERROR_TIMEOUT)
        ) {
            // File::drop performs one final native close. Keep that fallback
            // bounded if the explicit nonblocking close exhausted its deadline.
            self.session.set_timeout(100);
        }
        result.map_err(map_ssh_error)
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
        let timeout = self.request_timeout;
        let open = self.handle_mut(handle)?;
        if !open.access.can_read() {
            return Err(BackendError::PermissionDenied);
        }
        retry_io(timeout, || open.file.seek(SeekFrom::Start(offset))).map_err(map_io_error)?;
        let count = buffer.len().min(MAX_READ_PACKET);
        retry_io(timeout, || open.file.read(&mut buffer[..count])).map_err(map_io_error)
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
        let timeout = self.request_timeout;
        let open = self.handle_mut(handle)?;
        if !open.access.can_write() {
            return Err(BackendError::PermissionDenied);
        }
        // With SFTP APPEND set, the server selects EOF regardless of the
        // client offset. Otherwise use the caller's explicit byte offset.
        if !open.append {
            retry_io(timeout, || open.file.seek(SeekFrom::Start(offset))).map_err(map_io_error)?;
        }
        let count = buffer.len().min(MAX_WRITE_PACKET);
        retry_io(timeout, || open.file.write(&buffer[..count])).map_err(|error| {
            eprintln!(
                "orun-sftp-libssh2: SFTP WRITE failed offset={offset} requested={} code={:?} raw_os_error={:?} message={}",
                count,
                error.kind(),
                error.raw_os_error(),
                error
            );
            map_io_error(error)
        })
    }
    fn metadata(&mut self, path: &str) -> Result<RemoteMetadata, BackendError> {
        // LSTAT must describe the directory entry itself, including dangling
        // symlinks. Validate the followed target separately for confinement,
        // but do not use that target path for the final LSTAT request.
        let entry = self.canonical_new_path(path)?;
        self.validate_existing_path(path)?;
        let attrs = retry_ssh(self.request_timeout, || self.sftp.lstat(Path::new(&entry)))
            .map_err(map_ssh_error)?;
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
        let attrs = retry_ssh(self.request_timeout, || {
            self.sftp.lstat(Path::new(&canonical))
        })
        .map_err(map_ssh_error)?;
        Ok(convert_metadata(attrs))
    }
    fn metadata_follow(&mut self, path: &str) -> Result<RemoteMetadata, BackendError> {
        let canonical = self.canonical_path(path)?;
        let attrs = retry_ssh(self.request_timeout, || {
            self.sftp.stat(Path::new(&canonical))
        })
        .map_err(map_ssh_error)?;
        Ok(convert_metadata(attrs))
    }
    fn metadata_handle(&mut self, handle: BackendHandle) -> Result<RemoteMetadata, BackendError> {
        let timeout = self.request_timeout;
        let open = self.handle_mut(handle)?;
        let attrs = retry_ssh(timeout, || open.file.stat()).map_err(map_ssh_error)?;
        Ok(convert_metadata(attrs))
    }
    fn read_directory(&mut self, path: &str) -> Result<Vec<RemoteDirectoryEntry>, BackendError> {
        let canonical = self.canonical_path(path)?;
        let mut directory = retry_ssh(self.request_timeout, || {
            self.sftp.opendir(Path::new(&canonical))
        })
        .map_err(map_ssh_error)?;
        let mut entries = Vec::new();
        loop {
            match retry_ssh(self.request_timeout, || directory.readdir()) {
                Ok((path, attrs)) => {
                    // ssh2-rs returns the directory entry's name, not a
                    // path. Preserve "." and ".." as valid directory entries.
                    let name = match path.to_str() {
                        Some(name) if name != "." && name != ".." => name.to_owned(),
                        Some(_) => continue,
                        None => {
                            let result = retry_ssh(self.request_timeout, || directory.close());
                            if matches!(
                                &result,
                                Err(error) if error.code() == ErrorCode::Session(LIBSSH2_ERROR_TIMEOUT)
                            ) {
                                self.session.set_timeout(100);
                            }
                            return Err(BackendError::InvalidInput);
                        }
                    };
                    entries.push(RemoteDirectoryEntry {
                        name,
                        metadata: convert_metadata(attrs),
                    });
                }
                Err(error) if error.code() == ErrorCode::Session(LIBSSH2_ERROR_FILE) => break,
                Err(error) => {
                    let result = retry_ssh(self.request_timeout, || directory.close());
                    if matches!(
                        &result,
                        Err(error) if error.code() == ErrorCode::Session(LIBSSH2_ERROR_TIMEOUT)
                    ) {
                        self.session.set_timeout(100);
                    }
                    return Err(map_ssh_error(error));
                }
            }
        }
        match retry_ssh(self.request_timeout, || directory.close()) {
            Ok(()) => {}
            // ssh2-rs consumes the handle on any non-EAGAIN close result.
            // LIBSSH2_ERROR_FILE after READDIR EOF is therefore a completed
            // directory lifecycle, not a transport failure.
            Err(error) if error.code() == ErrorCode::Session(LIBSSH2_ERROR_FILE) => {}
            Err(error) => {
                if error.code() == ErrorCode::Session(LIBSSH2_ERROR_TIMEOUT) {
                    self.session.set_timeout(100);
                }
                return Err(map_ssh_error(error));
            }
        }
        Ok(entries)
    }
    fn remove_file(&mut self, path: &str) -> Result<(), BackendError> {
        let canonical = self.canonical_entry_path(path)?;
        retry_ssh(self.request_timeout, || {
            self.sftp.unlink(Path::new(&canonical))
        })
        .map_err(map_ssh_error)
    }
    fn create_directory(&mut self, path: &str, mode: u32) -> Result<(), BackendError> {
        let canonical = self.canonical_new_path(path)?;
        eprintln!(
            "orun-sftp-libssh2: MKDIR request path={canonical:?} mode=0o{:o}",
            mode & 0o7777
        );
        if self.path_exists(&canonical)? {
            eprintln!("orun-sftp-libssh2: MKDIR rejected existing path={canonical:?}");
            return Err(BackendError::AlreadyExists);
        }
        retry_ssh(self.request_timeout, || {
            self.sftp
                .mkdir(Path::new(&canonical), (mode & 0o7777) as i32)
        })
        .map_err(|error| {
            eprintln!(
                "orun-sftp-libssh2: MKDIR failed path={canonical:?} code={:?} message={}",
                error.code(),
                error.message()
            );
            map_ssh_error(error)
        })?;
        eprintln!("orun-sftp-libssh2: MKDIR succeeded path={canonical:?}");
        Ok(())
    }
    fn remove_directory(&mut self, path: &str) -> Result<(), BackendError> {
        let canonical = self.canonical_entry_path(path)?;
        if canonical == self.remote_root {
            return Err(BackendError::PermissionDenied);
        }
        retry_ssh(self.request_timeout, || {
            self.sftp.rmdir(Path::new(&canonical))
        })
        .map_err(map_ssh_error)
    }
    fn rename(&mut self, from: &str, to: &str, replace_existing: bool) -> Result<(), BackendError> {
        let source = self.canonical_entry_path(from)?;
        let destination = self.canonical_new_path(to)?;
        if !replace_existing && self.path_exists(&destination)? {
            return Err(BackendError::AlreadyExists);
        }
        eprintln!(
            "orun-sftp-libssh2: RENAME request source={source:?} destination={destination:?} replace_existing={replace_existing}"
        );
        if replace_existing {
            return self.posix_rename(&source, &destination);
        }
        retry_ssh(self.request_timeout, || {
            self.sftp.rename(
                Path::new(&source),
                Path::new(&destination),
                Some(RenameFlags::empty()),
            )
        })
        .map_err(|error| {
            eprintln!(
                "orun-sftp-libssh2: RENAME failed source={source:?} destination={destination:?} replace_existing={replace_existing} code={:?} message={}",
                error.code(),
                error.message()
            );
            map_ssh_error(error)
        })
    }
    fn set_len(&mut self, handle: BackendHandle, len: u64) -> Result<(), BackendError> {
        let timeout = self.request_timeout;
        let open = self.handle_mut(handle)?;
        retry_ssh(timeout, || {
            open.file.setstat(FileStat {
                size: Some(len),
                uid: None,
                gid: None,
                perm: None,
                atime: None,
                mtime: None,
            })
        })
        .map_err(map_ssh_error)
    }
    fn sync(&mut self, handle: BackendHandle) -> Result<(), BackendError> {
        let timeout = self.request_timeout;
        let open = self.handle_mut(handle)?;
        retry_ssh(timeout, || open.file.fsync()).map_err(map_ssh_error)
    }
}
impl Drop for Libssh2Backend {
    fn drop(&mut self) {
        let mut cleanup_timeout = self.request_timeout;
        for open in self.handles.values_mut() {
            if matches!(
                retry_ssh(self.request_timeout, || open.file.close()),
                Err(error) if error.code() == ErrorCode::Session(LIBSSH2_ERROR_TIMEOUT)
            ) {
                cleanup_timeout = Duration::from_millis(100);
            }
        }
        if cleanup_timeout != self.request_timeout {
            self.session.set_timeout(100);
        }
        self.handles.clear();
        if matches!(
            retry_ssh(cleanup_timeout, || self.sftp.shutdown()),
            Err(error) if error.code() == ErrorCode::Session(LIBSSH2_ERROR_TIMEOUT)
        ) {
            self.session.set_timeout(100);
        }
    }
}
/// Host identity discovered from an unauthenticated SSH handshake.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScannedHostKey {
    /// Complete OpenSSH public-key line suitable for strict pinning.
    pub openssh_line: String,
    /// OpenSSH SHA-256 fingerprint, without base64 padding.
    pub sha256_fingerprint: String,
    pub algorithm: String,
}

/// Retrieve the SSH host key presented by an endpoint without authenticating a user.
/// This is discovery only: callers MUST obtain explicit user approval before persisting
/// the key, and MUST explain that a first-use fingerprint is not an independent proof.
pub fn scan_host_key(
    host: &str,
    port: u16,
    timeout: Duration,
) -> Result<ScannedHostKey, BackendError> {
    if host.trim().is_empty() || port == 0 || timeout.is_zero() {
        return Err(BackendError::InvalidInput);
    }
    // Resolve the host/port tuple directly so IPv6 literals do not require
    // fragile bracket manipulation or ambiguous host:port string parsing.
    let mut tcp = None;
    for socket in (host, port)
        .to_socket_addrs()
        .map_err(|_| BackendError::Disconnected)?
    {
        if let Ok(stream) = TcpStream::connect_timeout(&socket, timeout) {
            tcp = Some(stream);
            break;
        }
    }
    let tcp = tcp.ok_or(BackendError::Disconnected)?;
    let tcp_fd = std::os::fd::AsRawFd::as_raw_fd(&tcp);
    let mut session = Session::new().map_err(map_ssh_error)?;
    session.set_timeout(duration_millis(timeout));
    session.set_tcp_stream(tcp);
    handshake_nonblocking(&mut session, tcp_fd, timeout, &mut |_| {})?;
    let (blob, kind) = session.host_key().ok_or(BackendError::Disconnected)?;
    let algorithm = host_key_algorithm(kind).ok_or(BackendError::Unsupported)?;
    if ssh_wire_key_type(blob) != Some(algorithm) {
        return Err(BackendError::InvalidInput);
    }
    let fingerprint = session
        .host_key_hash(HashType::Sha256)
        .ok_or(BackendError::Disconnected)?;
    Ok(ScannedHostKey {
        openssh_line: format!("{algorithm} {}", STANDARD.encode(blob)),
        sha256_fingerprint: format!(
            "SHA256:{}",
            STANDARD.encode(fingerprint).trim_end_matches('=')
        ),
        algorithm: algorithm.to_owned(),
    })
}

fn host_key_algorithm(kind: HostKeyType) -> Option<&'static str> {
    match kind {
        HostKeyType::Rsa => Some("ssh-rsa"),
        HostKeyType::Dss => Some("ssh-dss"),
        HostKeyType::Ecdsa256 => Some("ecdsa-sha2-nistp256"),
        HostKeyType::Ecdsa384 => Some("ecdsa-sha2-nistp384"),
        HostKeyType::Ecdsa521 => Some("ecdsa-sha2-nistp521"),
        HostKeyType::Ed25519 => Some("ssh-ed25519"),
        HostKeyType::Unknown => None,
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
        ErrorCode::Session(LIBSSH2_ERROR_TIMEOUT) => BackendError::TimedOut,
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
fn append_sftp_string(packet: &mut Vec<u8>, value: &[u8]) -> Result<(), BackendError> {
    let length = u32::try_from(value.len()).map_err(|_| BackendError::InvalidInput)?;
    packet.extend_from_slice(&length.to_be_bytes());
    packet.extend_from_slice(value);
    Ok(())
}
fn write_channel_all<W: Write>(
    channel: &mut W,
    bytes: &[u8],
    timeout: Duration,
) -> Result<(), BackendError> {
    let started = Instant::now();
    let mut offset = 0;
    while offset < bytes.len() {
        match channel.write(&bytes[offset..]) {
            Ok(0) => return Err(BackendError::Disconnected),
            Ok(written) => offset += written,
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                ) =>
            {
                if started.elapsed() >= timeout {
                    return Err(BackendError::TimedOut);
                }
                thread::sleep(Duration::from_millis(2));
            }
            Err(error) => return Err(map_io_error(error)),
        }
    }
    Ok(())
}
fn read_channel_exact<R: Read>(
    channel: &mut R,
    bytes: &mut [u8],
    timeout: Duration,
) -> Result<(), BackendError> {
    let started = Instant::now();
    let mut offset = 0;
    while offset < bytes.len() {
        match channel.read(&mut bytes[offset..]) {
            Ok(0) => return Err(BackendError::Disconnected),
            Ok(read) => offset += read,
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                ) =>
            {
                if started.elapsed() >= timeout {
                    return Err(BackendError::TimedOut);
                }
                thread::sleep(Duration::from_millis(2));
            }
            Err(error) => return Err(map_io_error(error)),
        }
    }
    Ok(())
}
fn write_sftp_packet(
    timeout: Duration,
    channel: &mut Channel,
    payload: &[u8],
) -> Result<(), BackendError> {
    let length = u32::try_from(payload.len()).map_err(|_| BackendError::InvalidInput)?;
    write_channel_all(channel, &length.to_be_bytes(), timeout)?;
    write_channel_all(channel, payload, timeout)
}
fn read_sftp_packet(timeout: Duration, channel: &mut Channel) -> Result<Vec<u8>, BackendError> {
    let mut length = [0u8; 4];
    read_channel_exact(channel, &mut length, timeout)?;
    let length = u32::from_be_bytes(length) as usize;
    if !(5..=64 * 1024).contains(&length) {
        return Err(BackendError::InvalidInput);
    }
    let mut payload = vec![0u8; length];
    read_channel_exact(channel, &mut payload, timeout)?;
    Ok(payload)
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
    struct WouldBlockWriter {
        bytes: Vec<u8>,
        block_once: bool,
    }
    impl Write for WouldBlockWriter {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            if self.block_once {
                self.block_once = false;
                return Err(io::ErrorKind::WouldBlock.into());
            }
            let count = bytes.len().min(2);
            self.bytes.extend_from_slice(&bytes[..count]);
            Ok(count)
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    struct WouldBlockReader {
        bytes: Vec<u8>,
        offset: usize,
        block_once: bool,
    }
    impl Read for WouldBlockReader {
        fn read(&mut self, output: &mut [u8]) -> io::Result<usize> {
            if self.block_once {
                self.block_once = false;
                return Err(io::ErrorKind::WouldBlock.into());
            }
            let count = output.len().min(2).min(self.bytes.len() - self.offset);
            output[..count].copy_from_slice(&self.bytes[self.offset..self.offset + count]);
            self.offset += count;
            Ok(count)
        }
    }
    #[test]
    fn channel_write_retries_partial_would_block_without_duplicating_bytes() {
        let mut writer = WouldBlockWriter {
            bytes: Vec::new(),
            block_once: true,
        };
        write_channel_all(&mut writer, b"posix-rename-packet", Duration::from_secs(1)).unwrap();
        assert_eq!(writer.bytes, b"posix-rename-packet");
    }
    #[test]
    fn channel_read_retries_partial_would_block_without_losing_bytes() {
        let mut reader = WouldBlockReader {
            bytes: b"posix-rename-response".to_vec(),
            offset: 0,
            block_once: true,
        };
        let mut output = [0u8; 21];
        read_channel_exact(&mut reader, &mut output, Duration::from_secs(1)).unwrap();
        assert_eq!(&output, b"posix-rename-response");
    }
    #[test]
    fn nonblocking_ssh_retry_repeats_eagain_until_success() {
        let mut attempts = 0;
        let result = retry_ssh(Duration::from_secs(1), || {
            attempts += 1;
            if attempts < 3 {
                Err(SshError::new(
                    ErrorCode::Session(LIBSSH2_ERROR_EAGAIN),
                    "operation would block",
                ))
            } else {
                Ok(42)
            }
        });
        assert_eq!(result.unwrap(), 42);
        assert_eq!(attempts, 3);
    }
    #[test]
    fn nonblocking_ssh_retry_has_a_bounded_timeout() {
        let error = retry_ssh(Duration::from_millis(5), || {
            Err::<(), _>(SshError::new(
                ErrorCode::Session(LIBSSH2_ERROR_EAGAIN),
                "operation would block",
            ))
        })
        .unwrap_err();
        assert_eq!(error.code(), ErrorCode::Session(LIBSSH2_ERROR_TIMEOUT));
    }
    #[test]
    fn nonblocking_io_retry_repeats_would_block_until_success() {
        let mut attempts = 0;
        let result = retry_io(Duration::from_secs(1), || {
            attempts += 1;
            if attempts < 3 {
                Err(io::Error::from(io::ErrorKind::WouldBlock))
            } else {
                Ok(7)
            }
        });
        assert_eq!(result.unwrap(), 7);
        assert_eq!(attempts, 3);
    }

    #[test]
    fn nonblocking_io_retry_preserves_short_write_count() {
        let mut attempts = 0;
        let written = retry_io(Duration::from_secs(1), || {
            attempts += 1;
            Ok::<usize, io::Error>(2)
        })
        .unwrap();
        assert_eq!(written, 2);
        assert_eq!(attempts, 1, "a short write is returned, not replayed");
    }

    #[test]
    fn nonblocking_io_retry_does_not_replay_ambiguous_connection_failure() {
        let mut attempts = 0;
        let error = retry_io(Duration::from_secs(1), || {
            attempts += 1;
            Err::<usize, _>(io::Error::from(io::ErrorKind::ConnectionReset))
        })
        .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::ConnectionReset);
        assert_eq!(attempts, 1, "a possibly-partial write must not be replayed");
    }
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
    fn host_key_algorithm_mapping_covers_supported_libssh2_types() {
        assert_eq!(host_key_algorithm(HostKeyType::Ed25519), Some("ssh-ed25519"));
        assert_eq!(
            host_key_algorithm(HostKeyType::Ecdsa256),
            Some("ecdsa-sha2-nistp256")
        );
        assert_eq!(host_key_algorithm(HostKeyType::Unknown), None);
    }

    #[test]
    fn host_key_fingerprint_uses_openssh_sha256_presentation() {
        let digest = [0u8; 32];
        let fingerprint = format!(
            "SHA256:{}",
            STANDARD.encode(digest).trim_end_matches('=')
        );
        assert!(fingerprint.starts_with("SHA256:"));
        assert!(!fingerprint.ends_with('='));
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
