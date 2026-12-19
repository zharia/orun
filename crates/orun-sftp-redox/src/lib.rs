//! Native Redox scheme adapter for the outbound SFTP client.
//!
//! This crate is intentionally excluded from the host workspace: redox-scheme
//! 0.12.0 currently uses a nightly feature. Its dedicated CI check compiles
//! this adapter against the pinned Redox scheme API on nightly.
//!
//! The transport is injected as one RemoteFileSystem backend per profile.
//! No host filesystem API, listener, or SFTP server is used here.

use std::collections::HashMap;

use orun_sftp_core::{
    AccessMode, BackendError, DirectorySnapshot, HandleError, HandleTable, OpenDirectoryRecord,
    OpenFileRecord, OpenOptions, OpenResourceRecord, OpenStatRecord, ProfileError, ProfileMount, ProfileName,
    ProfileTable, RemoteDirectoryEntry, RemoteFileSystem, RemoteMetadata, RemoteObjectKind,
    SchemePath,
};
use redox_scheme::{CallerCtx, OpenResult, RequestKind, Response, SignalBehavior, Socket};
use redox_scheme::scheme::{register_sync_scheme, SchemeState, SchemeSync};
use syscall::data::Stat;
use syscall::dirent::{DirentBuf, DirentKind, DirEntry};
use syscall::error::{
    Error, Result, EACCES, EBADF, ECONNRESET, EEXIST, EINVAL, EIO, EISDIR, ELOOP, ENOENT,
    ENOSPC, ENOTDIR, EOPNOTSUPP, ETIMEDOUT, EXDEV, EBUSY,
};
use syscall::flag::{
    AT_REMOVEDIR, O_ACCMODE, O_APPEND, O_CREAT, O_DIRECTORY, O_EXCL, O_NOFOLLOW, O_RDONLY,
    O_RDWR, O_STAT, O_TRUNC, O_WRONLY,
};
use syscall::schemev2::NewFdFlags;

/// Redox protocol O_CLOEXEC is not part of syscall::flag::O_FCNTL_MASK.
const O_CLOEXEC: usize = 0x0100_0000;
/// Redox carries the POSIX creation mode in the low twelve bits of open flags.
const O_MODE_MASK: usize = 0o7777;
// relibc's renameat2 uses the POSIX RENAME_NOREPLACE bit. Preserve the
// distinction between no-replace and ordinary POSIX replacement semantics
// when dispatching to the remote backend.
const RENAME_NOREPLACE: u32 = 0x01;

/// One native scheme instance. Each profile has its own backend/session object.
pub struct SftpScheme {
    profiles: ProfileTable,
    backends: HashMap<ProfileName, Box<dyn RemoteFileSystem>>,
    handles: HandleTable,
}

impl SftpScheme {
    pub fn new() -> Self {
        Self {
            profiles: ProfileTable::new(),
            backends: HashMap::new(),
            handles: HandleTable::new(),
        }
    }

    /// Register a profile and its already-configured outbound SFTP backend.
    /// Backend construction (credentials, host-key policy, connection setup)
    /// is deliberately outside the scheme adapter.
    pub fn add_profile<B>(&mut self, mount: ProfileMount, backend: B) -> Result<()>
    where
        B: RemoteFileSystem + 'static,
    {
        let name = mount.name.clone();
        self.profiles.insert(mount).map_err(map_profile_error)?;
        self.backends.insert(name, Box::new(backend));
        Ok(())
    }

    fn resolve_at(&self, dir_id: usize, path: &str) -> Result<SchemePath> {
        if dir_id == 0 || path.starts_with('/') {
            return SchemePath::parse(path).map_err(|_| Error::new(EINVAL));
        }

        let handle = u64::try_from(dir_id).map_err(|_| Error::new(EBADF))?;
        let resource = self
            .handles
            .get_resource(orun_sftp_core::SchemeHandle::from_raw(handle))
            .map_err(map_handle_error)?;
        // Redox relibc keeps the current working directory as an O_STAT
        // (O_PATH-like) descriptor. Such a descriptor is a valid directory
        // capability for *at operations even though it is not a readdir
        // handle. Accept it only when its captured metadata identifies a
        // directory; regular-file and non-directory descriptors remain invalid.
        let (profile, base_path) = match resource {
            OpenResourceRecord::Directory(directory) => (&directory.profile, &directory.path),
            OpenResourceRecord::Stat(stat)
                if stat.metadata.kind == RemoteObjectKind::Directory =>
            {
                (&stat.profile, &stat.path)
            }
            OpenResourceRecord::File(_) | OpenResourceRecord::Stat(_) => {
                return Err(Error::new(ENOTDIR));
            }
        };
        let remote = base_path.join(path).map_err(|_| Error::new(EINVAL))?;
        Ok(SchemePath::from_parts(profile.clone(), remote))
    }

    fn resolved(&self, path: &SchemePath) -> Result<orun_sftp_core::ResolvedRemotePath> {
        self.profiles.resolve(path).map_err(map_profile_error)
    }


    fn metadata_for_resource(&mut self, id: usize) -> Result<RemoteMetadata> {
        if id == 0 {
            return Ok(RemoteMetadata {
                kind: RemoteObjectKind::Directory,
                size: self.profiles.len() as u64,
                mode: 0o755,
            });
        }
        let handle = u64::try_from(id).map_err(|_| Error::new(EBADF))?;
        let resource = self
            .handles
            .get_resource(orun_sftp_core::SchemeHandle::from_raw(handle))
            .map_err(map_handle_error)?;
        match resource {
            OpenResourceRecord::File(file) => self.backends
                .get_mut(&file.profile)
                .ok_or(Error::new(ENOENT))?
                .metadata_handle(file.backend_handle)
                .map_err(map_backend_error),
            OpenResourceRecord::Directory(directory) => {
                let scheme_path = SchemePath::from_parts(directory.profile.clone(), directory.path.clone());
                let resolved = self.resolved(&scheme_path)?;
                self.backends
                    .get_mut(&directory.profile)
                    .ok_or(Error::new(ENOENT))?
                    .metadata(&resolved.remote_path)
                    .map_err(map_backend_error)
            }
            OpenResourceRecord::Stat(stat) => Ok(stat.metadata.clone()),
        }
    }

    fn directory_snapshot(&self, id: usize) -> Result<DirectorySnapshot> {
        if id == 0 {
            let entries = self
                .profiles
                .names()
                .into_iter()
                .map(|name| RemoteDirectoryEntry {
                    name: name.as_str().to_owned(),
                    metadata: RemoteMetadata {
                        kind: RemoteObjectKind::Directory,
                        size: 0,
                        mode: 0o755,
                    },
                })
                .collect();
            return DirectorySnapshot::new(entries).map_err(map_backend_error);
        }

        let handle = u64::try_from(id).map_err(|_| Error::new(EBADF))?;
        self.handles
            .get_directory(orun_sftp_core::SchemeHandle::from_raw(handle))
            .map(|record| record.snapshot.clone())
            .map_err(map_directory_handle_error)
    }

    fn resource_path(&self, id: usize) -> Result<String> {
        if id == 0 {
            return Ok("/scheme/sftp".to_owned());
        }
        let handle = u64::try_from(id).map_err(|_| Error::new(EBADF))?;
        let resource = self
            .handles
            .get_resource(orun_sftp_core::SchemeHandle::from_raw(handle))
            .map_err(map_handle_error)?;
        let (profile, path) = match resource {
            OpenResourceRecord::File(file) => (&file.profile, &file.path),
            OpenResourceRecord::Directory(directory) => (&directory.profile, &directory.path),
            OpenResourceRecord::Stat(stat) => (&stat.profile, &stat.path),
        };
        let suffix = path.as_relative_str();
        if suffix.is_empty() {
            Ok(format!("/scheme/sftp/{}", profile.as_str()))
        } else {
            Ok(format!("/scheme/sftp/{}/{}", profile.as_str(), suffix))
        }
    }

    fn stable_inode(path: &str) -> u64 {
        // FNV-1a: deterministic across process runs and Rust versions.
        let mut hash = 0xcbf29ce484222325u64;
        for byte in path.bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
        hash.max(2)
    }

    fn stat_from_metadata(path: &str, metadata: RemoteMetadata, stat: &mut Stat) {
        let kind = match metadata.kind {
            RemoteObjectKind::File => 0o100000,
            RemoteObjectKind::Directory => 0o040000,
            RemoteObjectKind::Symlink => 0o120000,
            RemoteObjectKind::Other => 0,
        };
        *stat = Stat::default();
        stat.st_ino = Self::stable_inode(path);
        stat.st_mode = (kind | (metadata.mode & 0o7777)) as u16;
        stat.st_nlink = 1;
        stat.st_size = metadata.size;
        stat.st_blksize = 4096;
        stat.st_blocks = metadata.size.saturating_add(511) / 512;
    }

    fn open_at_path(&mut self, path: SchemePath, flags: usize, fcntl_flags: u32) -> Result<OpenResult> {
        let stat_only = flags & O_STAT != 0;
        let nofollow = flags & O_NOFOLLOW != 0;

        let Some(profile) = path.profile().cloned() else {
            if flags & (O_CREAT | O_EXCL | O_TRUNC | O_APPEND) != 0 {
                return Err(Error::new(EISDIR));
            }
            let supported = O_ACCMODE | O_DIRECTORY | O_STAT | O_NOFOLLOW | O_CLOEXEC | O_MODE_MASK;
            if flags & !supported != 0
                || fcntl_flags as usize & !O_CLOEXEC != 0
            {
                eprintln!(
                    "orun-sftp-redox: root openat rejected flags=0x{flags:x}, fcntl_flags=0x{fcntl_flags:x}"
                );
                return Err(Error::new(EOPNOTSUPP));
            }
            if flags & O_ACCMODE != 0 && flags & O_ACCMODE != O_RDONLY {
                return Err(Error::new(EISDIR));
            }
            return open_result(0);
        };

        let supported_open_flags =
            O_ACCMODE | O_CREAT | O_EXCL | O_TRUNC | O_APPEND | O_DIRECTORY | O_STAT
                | O_NOFOLLOW | O_CLOEXEC | O_MODE_MASK;
        let supported_fcntl_flags = O_APPEND | O_CLOEXEC;
        if flags & !supported_open_flags != 0
            || fcntl_flags as usize & !supported_fcntl_flags != 0
        {
            eprintln!(
                "orun-sftp-redox: profile openat rejected flags=0x{flags:x}, fcntl_flags=0x{fcntl_flags:x}, supported_fcntl=0x{supported_fcntl_flags:x}"
            );
            return Err(Error::new(EOPNOTSUPP));
        }

        let resolved = self.resolved(&path)?;
        let backend = self.backends.get_mut(&profile).ok_or(Error::new(ENOENT))?;

        // O_STAT is Redox's O_PATH: it creates a metadata-only descriptor and
        // must not require read permission or allocate a remote SFTP file handle.
        if stat_only {
            if flags & (O_CREAT | O_EXCL | O_TRUNC | O_APPEND) != 0
                || fcntl_flags as usize & !O_CLOEXEC != 0
            {
                eprintln!(
                    "orun-sftp-redox: stat open rejected flags=0x{flags:x}, fcntl_flags=0x{fcntl_flags:x}"
                );
                return Err(Error::new(EINVAL));
            }
            let metadata = if nofollow {
                backend.metadata_nofollow(&resolved.remote_path)
            } else {
                backend.metadata_follow(&resolved.remote_path)
            }
            .map_err(map_backend_error)?;
            if flags & O_DIRECTORY != 0 && metadata.kind != RemoteObjectKind::Directory {
                return Err(Error::new(ENOTDIR));
            }
            let handle = self
                .handles
                .insert_stat(OpenStatRecord {
                    profile,
                    path: path.remote_path().clone(),
                    metadata,
                })
                .map_err(map_handle_error)?;
            return open_result(handle.raw());
        }

        eprintln!(
            "orun-sftp-redox: OPEN request path={:?} flags=0x{flags:x} fcntl_flags=0x{fcntl_flags:x}",
            resolved.remote_path
        );
        let create = flags & O_CREAT != 0;
        let exclusive = flags & O_EXCL != 0;
        let truncate = flags & O_TRUNC != 0;
        let append = flags & O_APPEND != 0 || fcntl_flags as usize & O_APPEND != 0;
        if exclusive && !create
            || truncate && !matches!(flags & O_ACCMODE, O_WRONLY | O_RDWR)
        {
            return Err(Error::new(EINVAL));
        }

        let options = OpenOptions {
            create,
            exclusive,
            truncate,
            append,
            mode: (flags & O_MODE_MASK) as u32,
        };

        let metadata = if nofollow {
            backend.metadata_nofollow(&resolved.remote_path)
        } else {
            backend.metadata_follow(&resolved.remote_path)
        };
        let metadata = match metadata {
            Ok(metadata) => Some(metadata),
            Err(BackendError::NotFound) if create => None,
            Err(error) => return Err(map_backend_error(error)),
        };

        if let Some(metadata) = metadata {
            if nofollow && metadata.kind == RemoteObjectKind::Symlink {
                return Err(Error::new(ELOOP));
            }
            if exclusive && create {
                return Err(Error::new(EEXIST));
            }
            if metadata.kind == RemoteObjectKind::Directory {
                // Redox relibc opens parent directories for renameat2 with
                // O_DIRECTORY | O_CLOEXEC and no O_ACCMODE bits. Treat that
                // valid directory-open form as read-only, matching the root
                // scheme and preserving write rejection for directories.
                let access = match flags & O_ACCMODE {
                    0 | O_RDONLY => AccessMode::ReadOnly,
                    O_WRONLY => AccessMode::WriteOnly,
                    O_RDWR => AccessMode::ReadWrite,
                    _ => return Err(Error::new(EINVAL)),
                };
                if access.can_write() {
                    return Err(Error::new(EISDIR));
                }
                let entries = backend
                    .read_directory(&resolved.remote_path)
                    .map_err(map_backend_error)?;
                let snapshot = DirectorySnapshot::new(entries).map_err(map_backend_error)?;
                let handle = self
                    .handles
                    .insert_directory(OpenDirectoryRecord {
                        profile,
                        path: path.remote_path().clone(),
                        snapshot,
                    })
                    .map_err(map_handle_error)?;
                return open_result(handle.raw());
            }
        } else {
            if !create {
                return Err(Error::new(ENOENT));
            }
            if flags & O_DIRECTORY != 0 {
                let mode = (flags & O_MODE_MASK) as u32;
                eprintln!(
                    "orun-sftp-redox: MKDIR request path={:?} mode=0o{mode:o}",
                    resolved.remote_path
                );
                backend
                    .create_directory(&resolved.remote_path, mode)
                    .map_err(|error| {
                        eprintln!(
                            "orun-sftp-redox: backend MKDIR failed path={:?} error={error:?}",
                            resolved.remote_path
                        );
                        map_backend_error(error)
                    })?;
                let entries = backend
                    .read_directory(&resolved.remote_path)
                    .map_err(|error| {
                        eprintln!(
                            "orun-sftp-redox: MKDIR listing failed path={:?} error={error:?}",
                            resolved.remote_path
                        );
                        map_backend_error(error)
                    })?;
                let snapshot = DirectorySnapshot::new(entries).map_err(map_backend_error)?;
                let handle = self
                    .handles
                    .insert_directory(OpenDirectoryRecord {
                        profile,
                        path: path.remote_path().clone(),
                        snapshot,
                    })
                    .map_err(map_handle_error)?;
                return open_result(handle.raw());
            }
        }

        if flags & O_DIRECTORY != 0 {
            return Err(Error::new(ENOTDIR));
        }
        // Redox mkdir is represented as O_CREAT | O_EXCL | O_DIRECTORY
        // with no O_RDONLY/O_WRONLY/O_RDWR access bits. Directory creation
        // returned above; only ordinary file opens require an access mode.
        let access = match flags & O_ACCMODE {
            O_RDONLY => AccessMode::ReadOnly,
            O_WRONLY => AccessMode::WriteOnly,
            O_RDWR => AccessMode::ReadWrite,
            _ => return Err(Error::new(EINVAL)),
        };
        let backend_handle = backend
            .open(&resolved.remote_path, access, options)
            .map_err(|error| {
                eprintln!(
                    "orun-sftp-redox: backend OPEN failed path={:?} access={access:?} options={options:?} error={error:?}",
                    resolved.remote_path
                );
                map_backend_error(error)
            })?;
        eprintln!(
            "orun-sftp-redox: OPEN succeeded path={:?} access={access:?} options={options:?} handle={:?}",
            resolved.remote_path,
            backend_handle
        );
        let handle = match self.handles.insert(OpenFileRecord {
            profile: profile.clone(),
            path: path.remote_path().clone(),
            backend_handle,
            access,
            append,
        }) {
            Ok(handle) => handle,
            Err(error) => {
                if let Some(backend) = self.backends.get_mut(&profile) {
                    let _ = backend.close(backend_handle);
                }
                return Err(map_handle_error(error));
            }
        };
        open_result(handle.raw())
    }

}

impl Default for SftpScheme {
    fn default() -> Self {
        Self::new()
    }
}

/// Register the named scheme in the current Redox namespace and service it
/// until the scheme socket closes. The caller must configure all profiles
/// before invoking this function.
pub fn serve(mut scheme: SftpScheme) -> Result<()> {
    let socket = Socket::create()?;
    let mut state = SchemeState::new();
    register_sync_scheme(&socket, "sftp", &mut scheme)?;

    loop {
        let Some(request) = socket.next_request(SignalBehavior::Restart)? else {
            break;
        };

        match request.kind() {
            RequestKind::Call(call) => {
                let caller = call.caller();
                let response = match call.op() {
                    Ok(op) => {
                        if matches!(
                            &op,
                            redox_scheme::scheme::Op::ParseError { .. }
                                | redox_scheme::scheme::Op::StdFsCall(_)
                                | redox_scheme::scheme::Op::Frenameat(_)
                                | redox_scheme::scheme::Op::Frename(_)
                        ) {
                            eprintln!("orun-sftp-redox: decoded filesystem operation: {op:?}");
                        }
                        op.handle_sync(caller, &mut scheme, &mut state)
                    }
                    Err(unparsed) => {
                        eprintln!("orun-sftp-redox: unrecognised scheme call opcode");
                        Response::new(
                            Err(syscall::error::Error::new(syscall::error::ENOSYS)),
                            unparsed,
                        )
                    }
                };
                if !socket.write_response(response, SignalBehavior::Restart)? {
                    break;
                }
            }
            RequestKind::SendFd(request) => {
                let response = Response::new(scheme.on_sendfd(&request), request);
                if !socket.write_response(response, SignalBehavior::Restart)? {
                    break;
                }
            }
            RequestKind::RecvFd(request) => {
                let response = Response::open_dup_like(scheme.on_recvfd(&request), request);
                if !socket.write_response(response, SignalBehavior::Restart)? {
                    break;
                }
            }
            RequestKind::OnClose { id } => {
                scheme.on_close(id);
                state.on_close(id);
            }
            RequestKind::OnDetach { id, pid } => {
                if let Ok(inode) = scheme.inode(id) {
                    state.on_detach(id, inode, pid);
                }
            }
            _ => {}
        }
    }

    Ok(())
}

impl SchemeSync for SftpScheme {
    fn scheme_root(&mut self) -> Result<usize> {
        Ok(0)
    }

    fn openat(
        &mut self,
        fd: usize,
        path: &str,
        flags: usize,
        fcntl_flags: u32,
        _ctx: &CallerCtx,
    ) -> Result<OpenResult> {
        eprintln!(
            "orun-sftp-redox: OPENAT request fd={fd} path={path:?} flags=0x{flags:x} fcntl_flags=0x{fcntl_flags:x}"
        );
        let path = self.resolve_at(fd, path).map_err(|error| {
            eprintln!("orun-sftp-redox: OPENAT path resolution failed fd={fd} path={path:?} error={error:?}");
            error
        })?;
        self.open_at_path(path, flags, fcntl_flags)
    }

    fn unlinkat(&mut self, fd: usize, path: &str, flags: usize, _ctx: &CallerCtx) -> Result<()> {
        eprintln!(
            "orun-sftp-redox: UNLINKAT request fd={fd} path={path:?} flags=0x{flags:x}"
        );
        let path = self.resolve_at(fd, path).map_err(|error| {
            eprintln!("orun-sftp-redox: UNLINKAT path resolution failed fd={fd} path={path:?} error={error:?}");
            error
        })?;
        let resolved = self.resolved(&path)?;
        if path.remote_path().is_root() {
            return Err(Error::new(EBUSY));
        }
        let backend = self.backends.get_mut(&resolved.profile).ok_or(Error::new(ENOENT))?;
        if flags & !AT_REMOVEDIR != 0 {
            return Err(Error::new(EINVAL));
        }
        if flags & AT_REMOVEDIR != 0 {
            backend.remove_directory(&resolved.remote_path).map_err(map_backend_error)
        } else {
            backend.remove_file(&resolved.remote_path).map_err(map_backend_error)
        }
    }

    fn read(
        &mut self,
        id: usize,
        buf: &mut [u8],
        offset: u64,
        _fcntl_flags: u32,
        _ctx: &CallerCtx,
    ) -> Result<usize> {
        let handle = u64::try_from(id).map_err(|_| Error::new(EBADF))?;
        let resource = self
            .handles
            .get_resource(orun_sftp_core::SchemeHandle::from_raw(handle))
            .map_err(map_handle_error)?
            .clone();
        let record = match resource {
            OpenResourceRecord::File(record) => record,
            OpenResourceRecord::Directory(_) => return Err(Error::new(EISDIR)),
            OpenResourceRecord::Stat(_) => return Err(Error::new(EBADF)),
        };
        if !record.access.can_read() {
            return Err(Error::new(EACCES));
        }
        self.backends
            .get_mut(&record.profile)
            .ok_or(Error::new(ENOENT))?
            .read(record.backend_handle, offset, buf)
            .map_err(map_backend_error)
    }

    fn write(
        &mut self,
        id: usize,
        buf: &[u8],
        offset: u64,
        _fcntl_flags: u32,
        _ctx: &CallerCtx,
    ) -> Result<usize> {
        let handle = u64::try_from(id).map_err(|_| Error::new(EBADF))?;
        let resource = self
            .handles
            .get_resource(orun_sftp_core::SchemeHandle::from_raw(handle))
            .map_err(map_handle_error)?
            .clone();
        let record = match resource {
            OpenResourceRecord::File(record) => record,
            OpenResourceRecord::Directory(_) => return Err(Error::new(EISDIR)),
            OpenResourceRecord::Stat(_) => return Err(Error::new(EBADF)),
        };
        if !record.access.can_write() {
            return Err(Error::new(EACCES));
        }
        let backend = self.backends.get_mut(&record.profile).ok_or(Error::new(ENOENT))?;
        eprintln!(
            "orun-sftp-redox: WRITE request profile={} path={:?} offset={offset} bytes={} append={}",
            record.profile.as_str(),
            record.path,
            buf.len(),
            record.append
        );
        let write_offset = if record.append {
            backend
                .metadata_handle(record.backend_handle)
                .map_err(map_backend_error)?
                .size
        } else {
            offset
        };
        backend
            .write(record.backend_handle, write_offset, buf)
            .map_err(|error| {
                eprintln!(
                    "orun-sftp-redox: backend WRITE failed profile={} path={:?} offset={write_offset} bytes={} error={error:?}",
                    record.profile.as_str(),
                    record.path,
                    buf.len()
                );
                map_backend_error(error)
            })
    }

    fn fsize(&mut self, id: usize, _ctx: &CallerCtx) -> Result<u64> {
        if id == 0 {
            return Ok(self.profiles.len() as u64);
        }
        let handle = u64::try_from(id).map_err(|_| Error::new(EBADF))?;
        if let Ok(directory) = self
            .handles
            .get_directory(orun_sftp_core::SchemeHandle::from_raw(handle))
        {
            return Ok(directory.snapshot.len() as u64);
        }
        let metadata = self.metadata_for_resource(id)?;
        Ok(metadata.size)
    }

    fn fpath(&mut self, id: usize, buf: &mut [u8], _ctx: &CallerCtx) -> Result<usize> {
        let path = self.resource_path(id)?;
        if buf.len() < path.len() {
            return Err(Error::new(EINVAL));
        }
        buf[..path.len()].copy_from_slice(path.as_bytes());
        Ok(path.len())
    }

    fn fstat(&mut self, id: usize, stat: &mut Stat, _ctx: &CallerCtx) -> Result<()> {
        let path = self.resource_path(id)?;
        let metadata = self.metadata_for_resource(id)?;
        Self::stat_from_metadata(&path, metadata, stat);
        Ok(())
    }

    fn getdents<'buf>(
        &mut self,
        id: usize,
        mut buf: DirentBuf<&'buf mut [u8]>,
        opaque_offset: u64,
    ) -> Result<DirentBuf<&'buf mut [u8]>> {
        let snapshot = self.directory_snapshot(id)?;
        let page = snapshot
            .page(opaque_offset, usize::MAX)
            .map_err(map_backend_error)?;
        let base_path = self.resource_path(id)?;
        let mut emitted = 0usize;
        for (index, entry) in page.entries.iter().enumerate() {
            let next_offset = opaque_offset
                .checked_add(index as u64)
                .and_then(|value| value.checked_add(1))
                .ok_or(Error::new(EINVAL))?;
            let full_path = format!("{}/{}", base_path.trim_end_matches('/'), entry.name);
            let inode = Self::stable_inode(&full_path);
            let kind = match entry.metadata.kind {
                RemoteObjectKind::File => DirentKind::Regular,
                RemoteObjectKind::Directory => DirentKind::Directory,
                RemoteObjectKind::Symlink => DirentKind::Symlink,
                RemoteObjectKind::Other => DirentKind::Unspecified,
            };
            match buf.entry(DirEntry {
                inode,
                next_opaque_id: next_offset,
                name: &entry.name,
                kind,
            }) {
                Ok(()) => emitted += 1,
                Err(error) if emitted > 0 && error.errno == EINVAL => break,
                Err(error) => return Err(error),
            }
        }
        Ok(buf)
    }

    fn frename(
        &mut self,
        id: usize,
        path: &str,
        _ctx: &CallerCtx,
    ) -> Result<usize> {
        // relibc may issue the descriptor-based Frename operation for rename()
        // rather than Frenameat. Keep both protocol entry points equivalent.
        let handle = u64::try_from(id).map_err(|_| Error::new(EBADF))?;
        let resource = self
            .handles
            .get_resource(orun_sftp_core::SchemeHandle::from_raw(handle))
            .map_err(map_handle_error)?
            .clone();
        let (profile, source_path) = match resource {
            OpenResourceRecord::File(record) => (record.profile, record.path),
            OpenResourceRecord::Directory(record) => (record.profile, record.path),
            OpenResourceRecord::Stat(record) => (record.profile, record.path),
        };
        eprintln!(
            "orun-sftp-redox: FRENAME request id={id} source_profile={} source_path={:?} destination={path:?}",
            profile.as_str(),
            source_path
        );
        let source = SchemePath::from_parts(profile.clone(), source_path);
        let destination = self.resolve_at(0, path)?;
        let source_resolved = self.resolved(&source)?;
        let destination_resolved = self.resolved(&destination)?;
        if source_resolved.profile != destination_resolved.profile {
            return Err(Error::new(EXDEV));
        }
        if source.remote_path().is_root() || destination.remote_path().is_root() {
            return Err(Error::new(EBUSY));
        }
        self.backends
            .get_mut(&profile)
            .ok_or(Error::new(ENOENT))?
            .rename(
                &source_resolved.remote_path,
                &destination_resolved.remote_path,
                true,
            )
            .map_err(map_backend_error)?;
        Ok(0)
    }

    fn frenameat(
        &mut self,
        old_dir: usize,
        old_path: &str,
        new_dir: usize,
        new_path: &str,
        flags: u32,
        _ctx: &CallerCtx,
    ) -> Result<usize> {
        eprintln!(
            "orun-sftp-redox: RENAME request old_dir={old_dir} old_path={old_path:?} new_dir={new_dir} new_path={new_path:?} flags=0x{flags:x}"
        );
        if flags & !RENAME_NOREPLACE != 0 {
            eprintln!("orun-sftp-redox: RENAME rejected unsupported flags=0x{flags:x}");
            return Err(Error::new(EOPNOTSUPP));
        }
        let old = self.resolve_at(old_dir, old_path).map_err(|error| {
            eprintln!("orun-sftp-redox: RENAME source resolution failed: {error:?}");
            error
        })?;
        let new = self.resolve_at(new_dir, new_path).map_err(|error| {
            eprintln!("orun-sftp-redox: RENAME destination resolution failed: {error:?}");
            error
        })?;
        let old_resolved = self.resolved(&old).map_err(|error| {
            eprintln!("orun-sftp-redox: RENAME source profile resolution failed: {error:?}");
            error
        })?;
        let new_resolved = self.resolved(&new).map_err(|error| {
            eprintln!("orun-sftp-redox: RENAME destination profile resolution failed: {error:?}");
            error
        })?;
        if old_resolved.profile != new_resolved.profile {
            eprintln!("orun-sftp-redox: RENAME rejected cross-profile move");
            return Err(Error::new(EXDEV));
        }
        if old.remote_path().is_root() || new.remote_path().is_root() {
            eprintln!("orun-sftp-redox: RENAME rejected profile-root path");
            return Err(Error::new(EBUSY));
        }
        let backend = self.backends.get_mut(&old_resolved.profile).ok_or(Error::new(ENOENT))?;
        backend
            .rename(
                &old_resolved.remote_path,
                &new_resolved.remote_path,
                flags & RENAME_NOREPLACE == 0,
            )
            .map_err(|error| {
                eprintln!(
                    "orun-sftp-redox: backend RENAME failed from={:?} to={:?} error={error:?}",
                    old_resolved.remote_path, new_resolved.remote_path
                );
                map_backend_error(error)
            })?;
        eprintln!(
            "orun-sftp-redox: RENAME succeeded from={:?} to={:?}",
            old_resolved.remote_path, new_resolved.remote_path
        );
        Ok(0)
    }

    fn ftruncate(&mut self, id: usize, len: u64, _ctx: &CallerCtx) -> Result<()> {
        let handle = u64::try_from(id).map_err(|_| Error::new(EBADF))?;
        let record = self
            .handles
            .get(orun_sftp_core::SchemeHandle::from_raw(handle))
            .map_err(map_handle_error)?
            .clone();
        if !record.access.can_write() {
            return Err(Error::new(EACCES));
        }
        self.backends
            .get_mut(&record.profile)
            .ok_or(Error::new(ENOENT))?
            .set_len(record.backend_handle, len)
            .map_err(map_backend_error)
    }

    fn fsync(&mut self, id: usize, _ctx: &CallerCtx) -> Result<()> {
        let handle = u64::try_from(id).map_err(|_| Error::new(EBADF))?;
        let record = self
            .handles
            .get(orun_sftp_core::SchemeHandle::from_raw(handle))
            .map_err(map_handle_error)?
            .clone();
        self.backends
            .get_mut(&record.profile)
            .ok_or(Error::new(ENOENT))?
            .sync(record.backend_handle)
            .map_err(map_backend_error)
    }

    fn inode(&self, id: usize) -> Result<usize> {
        let path = self.resource_path(id)?;
        usize::try_from(Self::stable_inode(&path)).map_err(|_| Error::new(EINVAL))
    }

    fn on_close(&mut self, id: usize) {
        let Ok(handle) = u64::try_from(id) else {
            return;
        };
        let Ok(resource) = self
            .handles
            .remove_resource(orun_sftp_core::SchemeHandle::from_raw(handle))
        else {
            return;
        };
        if let OpenResourceRecord::File(file) = resource {
            if let Some(backend) = self.backends.get_mut(&file.profile) {
                let _ = backend.close(file.backend_handle);
            }
        }
    }
}

fn open_result(id: u64) -> Result<OpenResult> {
    let number = usize::try_from(id).map_err(|_| Error::new(EINVAL))?;
    Ok(OpenResult::ThisScheme {
        number,
        flags: NewFdFlags::POSITIONED,
    })
}

fn map_profile_error(error: ProfileError) -> Error {
    match error {
        ProfileError::ProfileRequired => Error::new(EINVAL),
        ProfileError::Unknown => Error::new(ENOENT),
        ProfileError::Duplicate => Error::new(EEXIST),
    }
}

fn map_handle_error(error: HandleError) -> Error {
    match error {
        HandleError::Invalid | HandleError::WrongKind => Error::new(EBADF),
        HandleError::Exhausted => Error::new(ENOSPC),
    }
}

fn map_directory_handle_error(error: HandleError) -> Error {
    match error {
        HandleError::Invalid => Error::new(EBADF),
        HandleError::WrongKind => Error::new(ENOTDIR),
        HandleError::Exhausted => Error::new(ENOSPC),
    }
}


fn map_backend_error(error: BackendError) -> Error {
    match error {
        BackendError::NotFound => Error::new(ENOENT),
        BackendError::AlreadyExists => Error::new(EEXIST),
        BackendError::NotDirectory => Error::new(ENOTDIR),
        BackendError::IsDirectory => Error::new(EISDIR),
        BackendError::PermissionDenied => Error::new(EACCES),
        BackendError::InvalidHandle => Error::new(EBADF),
        BackendError::Unsupported => Error::new(EOPNOTSUPP),
        BackendError::TimedOut => Error::new(ETIMEDOUT),
        BackendError::Disconnected => Error::new(ECONNRESET),
        BackendError::NoSpace => Error::new(ENOSPC),
        BackendError::InvalidInput => Error::new(EINVAL),
        BackendError::Other => Error::new(EIO),
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashMap, HashSet};
    use std::sync::{Arc, Mutex};
    use syscall::dirent::{DirentHeader, DirentIter};
    use syscall::flag::{O_NOFOLLOW, O_NONBLOCK};

    #[derive(Default)]
    struct MemoryBackend {
        files: HashMap<String, Vec<u8>>,
        file_modes: HashMap<String, u32>,
        directories: HashSet<String>,
        directory_modes: HashMap<String, u32>,
        handles: HashMap<u64, String>,
        closed_handles: Arc<Mutex<Vec<u64>>>,
        next_handle: u64,
    }

    impl MemoryBackend {
        fn fixture() -> Self {
            let mut backend = Self::default();
            backend.directories.insert("/srv/root".to_owned());
            backend.directories.insert("/srv/root/sub".to_owned());
            backend
                .files
                .insert("/srv/root/sub/file.txt".to_owned(), b"hello".to_vec());
            backend
        }

        fn entry(name: &str, kind: RemoteObjectKind, size: u64) -> RemoteDirectoryEntry {
            RemoteDirectoryEntry {
                name: name.to_owned(),
                metadata: RemoteMetadata {
                    kind,
                    size,
                    mode: if kind == RemoteObjectKind::Directory {
                        0o755
                    } else {
                        0o644
                    },
                },
            }
        }
    }

    impl RemoteFileSystem for MemoryBackend {
        fn open(
            &mut self,
            path: &str,
            _access: AccessMode,
            options: OpenOptions,
        ) -> std::result::Result<orun_sftp_core::BackendHandle, BackendError> {
            if self.directories.contains(path) {
                return Err(BackendError::IsDirectory);
            }
            if self.files.contains_key(path) && options.create && options.exclusive {
                return Err(BackendError::AlreadyExists);
            }
            if !self.files.contains_key(path) {
                if !options.create {
                    return Err(BackendError::NotFound);
                }
                self.files.insert(path.to_owned(), Vec::new());
                self.file_modes.insert(path.to_owned(), options.mode);
            }
            if options.truncate {
                self.files.get_mut(path).unwrap().clear();
            }
            self.next_handle += 1;
            self.handles.insert(self.next_handle, path.to_owned());
            Ok(orun_sftp_core::BackendHandle(self.next_handle))
        }

        fn close(
            &mut self,
            handle: orun_sftp_core::BackendHandle,
        ) -> std::result::Result<(), BackendError> {
            self.handles
                .remove(&handle.0)
                .map(|_| {
                    self.closed_handles.lock().unwrap().push(handle.0);
                })
                .ok_or(BackendError::InvalidHandle)
        }

        fn read(
            &mut self,
            handle: orun_sftp_core::BackendHandle,
            offset: u64,
            buffer: &mut [u8],
        ) -> std::result::Result<usize, BackendError> {
            let path = self.handles.get(&handle.0).ok_or(BackendError::InvalidHandle)?;
            let data = self.files.get(path).ok_or(BackendError::NotFound)?;
            let start = usize::try_from(offset).map_err(|_| BackendError::InvalidInput)?;
            if start >= data.len() {
                return Ok(0);
            }
            let count = buffer.len().min(data.len() - start);
            buffer[..count].copy_from_slice(&data[start..start + count]);
            Ok(count)
        }

        fn write(
            &mut self,
            handle: orun_sftp_core::BackendHandle,
            offset: u64,
            buffer: &[u8],
        ) -> std::result::Result<usize, BackendError> {
            let path = self.handles.get(&handle.0).cloned().ok_or(BackendError::InvalidHandle)?;
            let data = self.files.get_mut(&path).ok_or(BackendError::NotFound)?;
            let start = usize::try_from(offset).map_err(|_| BackendError::InvalidInput)?;
            let end = start.checked_add(buffer.len()).ok_or(BackendError::NoSpace)?;
            if data.len() < end {
                data.resize(end, 0);
            }
            data[start..end].copy_from_slice(buffer);
            Ok(buffer.len())
        }

        fn metadata(
            &mut self,
            path: &str,
        ) -> std::result::Result<RemoteMetadata, BackendError> {
            if self.directories.contains(path) {
                let mut metadata = Self::entry("", RemoteObjectKind::Directory, 0).metadata;
                metadata.mode = self.directory_modes.get(path).copied().unwrap_or(0o755);
                return Ok(metadata);
            }
            if let Some(data) = self.files.get(path) {
                let mut metadata = Self::entry("", RemoteObjectKind::File, data.len() as u64).metadata;
                metadata.mode = self.file_modes.get(path).copied().unwrap_or(0o644);
                return Ok(metadata);
            }
            Err(BackendError::NotFound)
        }

        fn metadata_handle(
            &mut self,
            handle: orun_sftp_core::BackendHandle,
        ) -> std::result::Result<RemoteMetadata, BackendError> {
            let path = self.handles.get(&handle.0).cloned().ok_or(BackendError::InvalidHandle)?;
            self.metadata(&path)
        }

        fn read_directory(
            &mut self,
            path: &str,
        ) -> std::result::Result<Vec<RemoteDirectoryEntry>, BackendError> {
            if !self.directories.contains(path) {
                return Err(BackendError::NotDirectory);
            }
            let prefix = format!("{}/", path.trim_end_matches('/'));
            let mut entries = Vec::new();
            for directory in &self.directories {
                if let Some(name) = directory.strip_prefix(&prefix) {
                    if !name.is_empty() && !name.contains('/') {
                        entries.push(Self::entry(name, RemoteObjectKind::Directory, 0));
                    }
                }
            }
            for (file, data) in &self.files {
                if let Some(name) = file.strip_prefix(&prefix) {
                    if !name.is_empty() && !name.contains('/') {
                        entries.push(Self::entry(name, RemoteObjectKind::File, data.len() as u64));
                    }
                }
            }
            entries.sort_by(|left, right| left.name.cmp(&right.name));
            Ok(entries)
        }

        fn remove_file(&mut self, path: &str) -> std::result::Result<(), BackendError> {
            self.files.remove(path).map(|_| ()).ok_or(BackendError::NotFound)
        }

        fn create_directory(&mut self, path: &str, mode: u32) -> std::result::Result<(), BackendError> {
            if self.directories.contains(path) || self.files.contains_key(path) {
                return Err(BackendError::AlreadyExists);
            }
            self.directories.insert(path.to_owned());
            self.directory_modes.insert(path.to_owned(), mode);
            Ok(())
        }

        fn remove_directory(&mut self, path: &str) -> std::result::Result<(), BackendError> {
            let prefix = format!("{}/", path.trim_end_matches('/'));
            if self.files.keys().any(|item| item.starts_with(&prefix))
                || self.directories.iter().any(|item| item != path && item.starts_with(&prefix))
            {
                return Err(BackendError::Other);
            }
            self.directories.remove(path).then_some(()).ok_or(BackendError::NotFound)
        }

        fn rename(
            &mut self,
            from: &str,
            to: &str,
            replace_existing: bool,
        ) -> std::result::Result<(), BackendError> {
            let data = self.files.remove(from).ok_or(BackendError::NotFound)?;
            if self.directories.contains(to) || (!replace_existing && self.files.contains_key(to)) {
                self.files.insert(from.to_owned(), data);
                return Err(BackendError::AlreadyExists);
            }
            if replace_existing {
                self.files.remove(to);
            }
            self.files.insert(to.to_owned(), data);
            for path in self.handles.values_mut() {
                if path == from {
                    *path = to.to_owned();
                }
            }
            Ok(())
        }

        fn set_len(
            &mut self,
            handle: orun_sftp_core::BackendHandle,
            len: u64,
        ) -> std::result::Result<(), BackendError> {
            let path = self.handles.get(&handle.0).cloned().ok_or(BackendError::InvalidHandle)?;
            let len = usize::try_from(len).map_err(|_| BackendError::NoSpace)?;
            self.files.get_mut(&path).ok_or(BackendError::NotFound)?.resize(len, 0);
            Ok(())
        }

        fn sync(
            &mut self,
            handle: orun_sftp_core::BackendHandle,
        ) -> std::result::Result<(), BackendError> {
            self.handles
                .contains_key(&handle.0)
                .then_some(())
                .ok_or(BackendError::InvalidHandle)
        }
    }

    fn context() -> CallerCtx {
        // CallerCtx contains only integer identifiers; zero is a valid test
        // identity and the adapter does not consult its request tag.
        unsafe { std::mem::zeroed() }
    }

    fn scheme() -> SftpScheme {
        let mut scheme = SftpScheme::new();
        scheme
            .add_profile(
                ProfileMount {
                    name: ProfileName::parse("archive").unwrap(),
                    remote_root: orun_sftp_core::RemoteRoot::parse("/srv/root").unwrap(),
                },
                MemoryBackend::fixture(),
            )
            .unwrap();
        scheme
    }

    fn opened_id(result: OpenResult) -> usize {
        match result {
            OpenResult::ThisScheme { number, .. } => number,
            _ => panic!("expected a resource owned by the SFTP scheme"),
        }
    }

    #[test]
    fn scheme_root_lists_profiles_without_remote_io() {
        let scheme = scheme();
        let snapshot = scheme.directory_snapshot(0).unwrap();
        let page = snapshot.page(0, 8).unwrap();
        assert_eq!(page.entries.len(), 1);
        assert_eq!(page.entries[0].name, "archive");
        assert_eq!(page.entries[0].metadata.kind, RemoteObjectKind::Directory);
    }

    #[test]
    fn openat_resolves_paths_relative_to_remote_directory_handles() {
        let mut scheme = scheme();
        let ctx = context();
        let directory = opened_id(
            scheme
                .openat(0, "archive/sub", O_RDONLY | O_DIRECTORY, 0, &ctx)
                .unwrap(),
        );
        let file = opened_id(
            scheme
                .openat(directory, "file.txt", O_RDONLY, 0, &ctx)
                .unwrap(),
        );

        let mut bytes = [0u8; 4];
        assert_eq!(scheme.read(file, &mut bytes, 1, 0, &ctx).unwrap(), 4);
        assert_eq!(&bytes, b"ello");
        assert_eq!(
            scheme.resolve_at(directory, "../outside").unwrap_err().errno,
            EINVAL
        );
    }

    #[test]
    fn openat_accepts_nofollow_for_regular_files_and_rejects_unsupported_descriptor_flags() {
        let mut scheme = scheme();
        let ctx = context();
        let file = opened_id(
            scheme
                .openat(0, "archive/sub/file.txt", O_RDONLY | O_NOFOLLOW, 0, &ctx)
                .unwrap(),
        );
        scheme.on_close(file);
        assert_eq!(
            scheme
                .openat(0, "archive/sub/file.txt", O_RDONLY, O_NONBLOCK as u32, &ctx)
                .unwrap_err()
                .errno,
            EOPNOTSUPP
        );
        assert_eq!(
            scheme
                .openat(0, "archive/sub/file.txt", O_RDONLY | O_NONBLOCK, 0, &ctx)
                .unwrap_err()
                .errno,
            EOPNOTSUPP
        );
    }

    #[test]
    fn o_stat_and_cloexec_create_metadata_only_resources() {
        let mut scheme = scheme();
        let ctx = context();

        let file = opened_id(
            scheme
                .openat(0, "archive/sub/file.txt", O_STAT | O_CLOEXEC, 0, &ctx)
                .unwrap(),
        );
        let mut stat = Stat::default();
        scheme.fstat(file, &mut stat, &ctx).unwrap();
        assert_eq!(stat.st_size, 5);
        assert_eq!(stat.st_mode & 0o170000, 0o100000);
        assert_eq!(
            scheme.read(file, &mut [0u8; 1], 0, 0, &ctx).unwrap_err().errno,
            EBADF
        );
        assert_eq!(
            scheme.write(file, b"x", 0, 0, &ctx).unwrap_err().errno,
            EBADF
        );
        scheme.on_close(file);
        assert_eq!(scheme.fstat(file, &mut stat, &ctx).unwrap_err().errno, EBADF);

        let directory = opened_id(
            scheme
                .openat(0, "archive/sub", O_STAT | O_CLOEXEC | O_DIRECTORY, 0, &ctx)
                .unwrap(),
        );
        scheme.fstat(directory, &mut stat, &ctx).unwrap();
        assert_eq!(stat.st_mode & 0o170000, 0o040000);
        let mut storage = [0u8; 128];
        let buffer = DirentBuf::new(
            &mut storage[..],
            std::mem::size_of::<DirentHeader>() as u16,
        )
        .unwrap();
        assert_eq!(scheme.getdents(directory, buffer, 0).unwrap_err().errno, ENOTDIR);
    }

    #[test]
    fn openat_accepts_cloexec_in_descriptor_flags() {
        let mut scheme = scheme();
        let ctx = context();
        let directory = opened_id(
            scheme
                .openat(
                    0,
                    "archive",
                    O_RDONLY | O_DIRECTORY,
                    O_CLOEXEC as u32,
                    &ctx,
                )
                .unwrap(),
        );
        assert_eq!(scheme.directory_snapshot(directory).unwrap().len(), 1);
    }

    #[test]
    fn scheme_root_rejects_mutating_open_modes() {
        let mut scheme = scheme();
        let ctx = context();
        assert_eq!(
            scheme.openat(0, "", O_WRONLY, 0, &ctx).unwrap_err().errno,
            EISDIR
        );
        assert_eq!(
            scheme
                .openat(0, "", O_RDONLY | O_CREAT, 0, &ctx)
                .unwrap_err()
                .errno,
            EISDIR
        );
    }

    #[test]
    fn openat_accepts_and_preserves_redox_creation_mode_bits() {
        let mut scheme = scheme();
        let ctx = context();
        let file = opened_id(
            scheme
                .openat(
                    0,
                    "archive/sub/new-mode.txt",
                    O_WRONLY | O_CREAT | O_TRUNC | O_CLOEXEC | 0o640,
                    0,
                    &ctx,
                )
                .unwrap(),
        );
        let mut stat = Stat::default();
        scheme.fstat(file, &mut stat, &ctx).unwrap();
        assert_eq!(stat.st_mode & 0o7777, 0o640);
        scheme.on_close(file);
    }

    #[test]
    fn profile_root_cannot_be_removed_or_renamed() {
        let mut scheme = scheme();
        let ctx = context();
        assert_eq!(
            scheme.unlinkat(0, "archive", AT_REMOVEDIR, &ctx).unwrap_err().errno,
            EBUSY
        );
        assert_eq!(
            scheme
                .frenameat(0, "archive", 0, "archive/renamed-profile", 0, &ctx)
                .unwrap_err()
                .errno,
            EBUSY
        );
    }

    #[test]
    fn openat_creates_remote_directories_with_directory_create_flags() {
        let mut scheme = scheme();
        let ctx = context();
        let directory = opened_id(
            scheme
                .openat(
                    0,
                    "archive/new-directory",
                    O_RDONLY | O_CREAT | O_DIRECTORY | 0o750,
                    0,
                    &ctx,
                )
                .unwrap(),
        );
        assert_eq!(scheme.fsize(directory, &ctx).unwrap(), 0);
        assert_eq!(
            scheme
                .directory_snapshot(directory)
                .unwrap()
                .len(),
            0
        );
        let mut stat = Stat::default();
        scheme.fstat(directory, &mut stat, &ctx).unwrap();
        assert_eq!(stat.st_mode & 0o7777, 0o750);
    }

    #[test]
    fn getdents_serializes_redox_dirents_and_stable_cookies() {
        let mut scheme = scheme();
        let ctx = context();
        let directory = opened_id(
            scheme
                .openat(0, "archive/sub", O_RDONLY | O_DIRECTORY, 0, &ctx)
                .unwrap(),
        );
        let mut bytes = [0u8; 256];
        let buffer = DirentBuf::new(&mut bytes[..], std::mem::size_of::<DirentHeader>() as u16)
            .unwrap();
        let buffer = scheme.getdents(directory, buffer, 0).unwrap();
        let written = buffer.finalize();
        let entries: Vec<_> = DirentIter::new(&bytes[..written])
            .map(|entry| {
                let (_, name) = entry.unwrap();
                let nul = name.iter().position(|byte| *byte == 0).unwrap_or(name.len());
                std::str::from_utf8(&name[..nul]).unwrap().to_owned()
            })
            .collect();
        assert_eq!(entries, vec!["file.txt"]);
    }

    #[test]
    fn directory_open_without_access_mode_is_read_only() {
        let mut scheme = scheme();
        let ctx = context();
        let directory = opened_id(
            scheme
                .openat(0, "archive/sub", O_DIRECTORY | O_CLOEXEC, 0, &ctx)
                .unwrap(),
        );
        let page = scheme.directory_snapshot(directory).unwrap().page(0, 8).unwrap();
        assert_eq!(page.entries.len(), 1);
        assert_eq!(page.entries[0].name, "file.txt");
        scheme.on_close(directory);
    }

    #[test]
    fn openat_resolves_paths_relative_to_o_stat_directory_handles() {
        let mut scheme = scheme();
        let ctx = context();
        let directory = opened_id(
            scheme
                .openat(0, "archive/sub", O_STAT | O_DIRECTORY | O_CLOEXEC, 0, &ctx)
                .unwrap(),
        );
        let file = opened_id(
            scheme
                .openat(directory, "file.txt", O_RDONLY, 0, &ctx)
                .unwrap(),
        );

        let mut bytes = [0u8; 4];
        assert_eq!(scheme.read(file, &mut bytes, 1, 0, &ctx).unwrap(), 4);
        assert_eq!(&bytes, b"ello");
        assert_eq!(
            scheme.resolve_at(directory, "../outside").unwrap_err().errno,
            EINVAL
        );
    }

    #[test]
    fn frenameat_resolves_paths_relative_to_o_stat_directory_handles() {
        let mut scheme = scheme();
        let ctx = context();
        let directory = opened_id(
            scheme
                .openat(0, "archive/sub", O_STAT | O_DIRECTORY | O_CLOEXEC, 0, &ctx)
                .unwrap(),
        );

        assert_eq!(
            scheme
                .frenameat(
                    directory,
                    "file.txt",
                    directory,
                    "renamed-via-stat-dirfd.txt",
                    RENAME_NOREPLACE,
                    &ctx,
                )
                .unwrap(),
            0
        );
        let backend = scheme
            .backends
            .get_mut(&ProfileName::parse("archive").unwrap())
            .unwrap();
        assert_eq!(
            backend.metadata("/srv/root/sub/renamed-via-stat-dirfd.txt").unwrap().size,
            5
        );
        assert_eq!(
            backend.metadata("/srv/root/sub/file.txt"),
            Err(BackendError::NotFound)
        );
    }

    #[test]
    fn unlinkat_resolves_paths_relative_to_o_stat_directory_handles() {
        let mut scheme = scheme();
        let ctx = context();
        let directory = opened_id(
            scheme
                .openat(0, "archive/sub", O_STAT | O_DIRECTORY | O_CLOEXEC, 0, &ctx)
                .unwrap(),
        );

        scheme.unlinkat(directory, "file.txt", 0, &ctx).unwrap();
        assert_eq!(
            scheme
                .backends
                .get_mut(&ProfileName::parse("archive").unwrap())
                .unwrap()
                .metadata("/srv/root/sub/file.txt"),
            Err(BackendError::NotFound)
        );
    }

    #[test]
    fn resolve_at_rejects_stat_only_file_handles_as_directory_capabilities() {
        let mut scheme = scheme();
        let ctx = context();
        let file = opened_id(
            scheme
                .openat(0, "archive/sub/file.txt", O_STAT | O_CLOEXEC, 0, &ctx)
                .unwrap(),
        );

        assert_eq!(scheme.resolve_at(file, "child").unwrap_err().errno, ENOTDIR);
    }

    #[test]
    fn openat_dot_resolves_to_same_directory_from_o_stat_cwd() {
        let mut scheme = scheme();
        let ctx = context();
        let cwd = opened_id(
            scheme
                .openat(0, "archive/sub", O_STAT | O_DIRECTORY | O_CLOEXEC, 0, &ctx)
                .unwrap(),
        );
        let directory = opened_id(
            scheme
                .openat(cwd, ".", O_DIRECTORY | O_CLOEXEC, 0, &ctx)
                .unwrap(),
        );

        let page = scheme.directory_snapshot(directory).unwrap().page(0, 8).unwrap();
        assert_eq!(page.entries.len(), 1);
        assert_eq!(page.entries[0].name, "file.txt");
    }

    #[test]
    fn frenameat_works_with_parent_handles_opened_as_dot_from_o_stat_cwd() {
        let mut scheme = scheme();
        let ctx = context();
        let cwd = opened_id(
            scheme
                .openat(0, "archive/sub", O_STAT | O_DIRECTORY | O_CLOEXEC, 0, &ctx)
                .unwrap(),
        );
        let parent = opened_id(
            scheme
                .openat(cwd, ".", O_DIRECTORY | O_CLOEXEC, 0, &ctx)
                .unwrap(),
        );

        assert_eq!(
            scheme
                .frenameat(
                    parent,
                    "file.txt",
                    parent,
                    "renamed-via-dot-parent.txt",
                    RENAME_NOREPLACE,
                    &ctx,
                )
                .unwrap(),
            0
        );
        let backend = scheme
            .backends
            .get_mut(&ProfileName::parse("archive").unwrap())
            .unwrap();
        assert_eq!(
            backend.metadata("/srv/root/sub/renamed-via-dot-parent.txt").unwrap().size,
            5
        );
        assert_eq!(
            backend.metadata("/srv/root/sub/file.txt"),
            Err(BackendError::NotFound)
        );
    }

    #[test]
    fn mkdir_openat_without_access_mode_creates_remote_directory() {
        let mut scheme = scheme();
        let ctx = context();
        let result = scheme
            .openat(0, "archive/sub/new-directory", O_CREAT | O_EXCL | O_DIRECTORY | 0o755, 0, &ctx)
            .unwrap();
        let id = opened_id(result);
        let metadata = scheme
            .backends
            .get_mut(&ProfileName::parse("archive").unwrap())
            .unwrap()
            .metadata("/srv/root/sub/new-directory")
            .unwrap();
        assert_eq!(metadata.kind, RemoteObjectKind::Directory);
        scheme.on_close(id);
    }

    #[test]
    fn frename_moves_an_open_remote_file_to_a_new_profile_path() {
        let mut scheme = scheme();
        let ctx = context();
        let file = opened_id(
            scheme
                .openat(0, "archive/sub/file.txt", O_RDONLY, 0, &ctx)
                .unwrap(),
        );

        assert_eq!(
            scheme
                .frename(file, "archive/sub/renamed-via-frename.txt", &ctx)
                .unwrap(),
            0
        );

        let profile = ProfileName::parse("archive").unwrap();
        let backend = scheme.backends.get_mut(&profile).unwrap();
        assert_eq!(
            backend
                .metadata("/srv/root/sub/renamed-via-frename.txt")
                .unwrap()
                .size,
            5
        );
        assert_eq!(
            backend.metadata("/srv/root/sub/file.txt"),
            Err(BackendError::NotFound)
        );
    }

    #[test]
    fn frenameat_resolves_names_relative_to_an_open_directory() {
        let mut scheme = scheme();
        let ctx = context();
        let directory = opened_id(
            scheme
                .openat(0, "archive/sub", O_RDONLY | O_DIRECTORY, 0, &ctx)
                .unwrap(),
        );

        assert_eq!(
            scheme
                .frenameat(
                    directory,
                    "file.txt",
                    directory,
                    "renamed.txt",
                    RENAME_NOREPLACE,
                    &ctx,
                )
                .unwrap(),
            0
        );
        assert_eq!(
            scheme
                .backends
                .get_mut(&ProfileName::parse("archive").unwrap())
                .unwrap()
                .metadata("/srv/root/sub/renamed.txt")
                .unwrap()
                .size,
            5
        );
        assert_eq!(
            scheme
                .backends
                .get_mut(&ProfileName::parse("archive").unwrap())
                .unwrap()
                .metadata("/srv/root/sub/file.txt"),
            Err(BackendError::NotFound)
        );
    }

    #[test]
    fn frenameat_replaces_existing_destination_without_noreplace_flag() {
        let mut scheme = scheme();
        let ctx = context();
        let directory = opened_id(
            scheme
                .openat(0, "archive/sub", O_RDONLY | O_DIRECTORY, 0, &ctx)
                .unwrap(),
        );
        let existing = opened_id(
            scheme
                .openat(
                    directory,
                    "existing.txt",
                    O_WRONLY | O_CREAT | O_EXCL | 0o600,
                    0,
                    &ctx,
                )
                .unwrap(),
        );
        scheme.write(existing, b"keep", 0, 0, &ctx).unwrap();
        scheme.on_close(existing);

        assert_eq!(
            scheme
                .frenameat(
                    directory,
                    "file.txt",
                    directory,
                    "existing.txt",
                    0,
                    &ctx,
                )
                .unwrap(),
            0
        );

        let destination = opened_id(
            scheme
                .openat(directory, "existing.txt", O_RDONLY, 0, &ctx)
                .unwrap(),
        );
        let mut bytes = [0u8; 8];
        assert_eq!(scheme.read(destination, &mut bytes, 0, 0, &ctx).unwrap(), 5);
        assert_eq!(&bytes[..5], b"hello");
        scheme.on_close(destination);
        assert_eq!(
            scheme
                .openat(directory, "file.txt", O_RDONLY, 0, &ctx)
                .unwrap_err()
                .errno,
            ENOENT
        );
    }

    #[test]
    fn frenameat_noreplace_preserves_an_existing_destination() {
        let mut scheme = scheme();
        let ctx = context();
        let directory = opened_id(
            scheme
                .openat(0, "archive/sub", O_RDONLY | O_DIRECTORY, 0, &ctx)
                .unwrap(),
        );
        let existing = opened_id(
            scheme
                .openat(
                    directory,
                    "existing.txt",
                    O_WRONLY | O_CREAT | O_EXCL | 0o600,
                    0,
                    &ctx,
                )
                .unwrap(),
        );
        assert_eq!(scheme.write(existing, b"keep", 0, 0, &ctx).unwrap(), 4);
        scheme.on_close(existing);

        assert_eq!(
            scheme
                .frenameat(
                    directory,
                    "file.txt",
                    directory,
                    "existing.txt",
                    RENAME_NOREPLACE,
                    &ctx,
                )
                .unwrap_err()
                .errno,
            EEXIST
        );

        let source = opened_id(
            scheme
                .openat(directory, "file.txt", O_RDONLY, 0, &ctx)
                .unwrap(),
        );
        let mut source_bytes = [0u8; 8];
        assert_eq!(
            scheme.read(source, &mut source_bytes, 0, 0, &ctx).unwrap(),
            5
        );
        assert_eq!(&source_bytes[..5], b"hello");
        scheme.on_close(source);

        let destination = opened_id(
            scheme
                .openat(directory, "existing.txt", O_RDONLY, 0, &ctx)
                .unwrap(),
        );
        let mut destination_bytes = [0u8; 8];
        assert_eq!(
            scheme
                .read(destination, &mut destination_bytes, 0, 0, &ctx)
                .unwrap(),
            4
        );
        assert_eq!(&destination_bytes[..4], b"keep");
        scheme.on_close(destination);
    }

    #[test]
    fn frenameat_rejects_unsupported_renameat2_flags() {
        let mut scheme = scheme();
        let ctx = context();
        assert_eq!(
            scheme
                .frenameat(
                    0,
                    "archive/sub/file.txt",
                    0,
                    "archive/sub/renamed.txt",
                    0x02,
                    &ctx,
                )
                .unwrap_err()
                .errno,
            EOPNOTSUPP
        );
    }

    #[test]
    fn frenameat_without_noreplace_replaces_existing_destination() {
        let mut scheme = scheme();
        let ctx = context();
        let directory = opened_id(
            scheme
                .openat(0, "archive/sub", O_RDONLY | O_DIRECTORY, 0, &ctx)
                .unwrap(),
        );
        let existing = opened_id(
            scheme
                .openat(
                    directory,
                    "renamed.txt",
                    O_WRONLY | O_CREAT | O_TRUNC | 0o644,
                    0,
                    &ctx,
                )
                .unwrap(),
        );
        assert_eq!(scheme.write(existing, b"old", 0, 0, &ctx).unwrap(), 3);
        scheme.on_close(existing);

        assert_eq!(
            scheme
                .frenameat(directory, "file.txt", directory, "renamed.txt", 0, &ctx)
                .unwrap(),
            0
        );
        let renamed = opened_id(
            scheme
                .openat(directory, "renamed.txt", O_RDONLY, 0, &ctx)
                .unwrap(),
        );
        let mut bytes = [0u8; 8];
        assert_eq!(scheme.read(renamed, &mut bytes, 0, 0, &ctx).unwrap(), 5);
        assert_eq!(&bytes[..5], b"hello");
        scheme.on_close(renamed);
        assert_eq!(
            scheme
                .openat(directory, "file.txt", O_RDONLY, 0, &ctx)
                .unwrap_err()
                .errno,
            ENOENT
        );
    }

    #[test]
    fn frenameat_rejects_unsupported_rename_flags() {
        let mut scheme = scheme();
        let ctx = context();
        assert_eq!(
            scheme
                .frenameat(0, "archive/sub/file.txt", 0, "archive/sub/renamed.txt", 0x02, &ctx)
                .unwrap_err()
                .errno,
            EOPNOTSUPP
        );
    }

    #[test]
    fn frenameat_noreplace_rejects_existing_destination() {
        let mut scheme = scheme();
        let ctx = context();
        let directory = opened_id(
            scheme
                .openat(0, "archive/sub", O_RDONLY | O_DIRECTORY, 0, &ctx)
                .unwrap(),
        );
        let existing = opened_id(
            scheme
                .openat(
                    directory,
                    "renamed.txt",
                    O_WRONLY | O_CREAT | O_TRUNC | 0o644,
                    0,
                    &ctx,
                )
                .unwrap(),
        );
        assert_eq!(scheme.write(existing, b"old", 0, 0, &ctx).unwrap(), 3);
        scheme.on_close(existing);

        assert_eq!(
            scheme
                .frenameat(
                    directory,
                    "file.txt",
                    directory,
                    "renamed.txt",
                    RENAME_NOREPLACE,
                    &ctx,
                )
                .unwrap_err()
                .errno,
            EEXIST
        );
        let source = opened_id(
            scheme
                .openat(directory, "file.txt", O_RDONLY, 0, &ctx)
                .unwrap(),
        );
        let mut source_bytes = [0u8; 8];
        assert_eq!(scheme.read(source, &mut source_bytes, 0, 0, &ctx).unwrap(), 5);
        assert_eq!(&source_bytes[..5], b"hello");
        scheme.on_close(source);

        let destination = opened_id(
            scheme
                .openat(directory, "renamed.txt", O_RDONLY, 0, &ctx)
                .unwrap(),
        );
        let mut destination_bytes = [0u8; 8];
        assert_eq!(
            scheme
                .read(destination, &mut destination_bytes, 0, 0, &ctx)
                .unwrap(),
            3
        );
        assert_eq!(&destination_bytes[..3], b"old");
        scheme.on_close(destination);
    }

    #[test]
    fn append_uses_remote_eof_and_sync_reaches_backend() {
        let mut scheme = scheme();
        let ctx = context();
        let file = opened_id(
            scheme
                .openat(0, "archive/sub/file.txt", O_RDWR | O_APPEND, 0, &ctx)
                .unwrap(),
        );

        scheme
            .frenameat(
                0,
                "archive/sub/file.txt",
                0,
                "archive/sub/renamed-append.txt",
                0,
                &ctx,
            )
            .unwrap();

        // Append must obtain EOF from the still-open remote handle, not the
        // pathname captured at open time (which no longer exists after rename).
        assert_eq!(scheme.write(file, b"!", 0, 0, &ctx).unwrap(), 1);
        scheme.fsync(file, &ctx).unwrap();

        let mut bytes = [0u8; 6];
        assert_eq!(scheme.read(file, &mut bytes, 0, 0, &ctx).unwrap(), 6);
        assert_eq!(&bytes, b"hello!");
    }

    #[test]
    fn file_and_directory_operations_return_distinct_errors() {
        let mut scheme = scheme();
        let ctx = context();
        let directory = opened_id(
            scheme
                .openat(0, "archive/sub", O_RDONLY | O_DIRECTORY, 0, &ctx)
                .unwrap(),
        );
        let file = opened_id(
            scheme
                .openat(0, "archive/sub/file.txt", O_RDONLY, 0, &ctx)
                .unwrap(),
        );

        assert_eq!(
            scheme.read(directory, &mut [0u8; 1], 0, 0, &ctx).unwrap_err().errno,
            EISDIR
        );
        let mut storage = [0u8; 128];
        let buffer = DirentBuf::new(
            &mut storage[..],
            std::mem::size_of::<DirentHeader>() as u16,
        )
        .unwrap();
        assert_eq!(
            scheme.getdents(file, buffer, 0).unwrap_err().errno,
            ENOTDIR
        );
    }

    #[test]
    fn renameat_resolves_relative_names_against_open_directory_handles() {
        let mut scheme = scheme();
        let ctx = context();
        let directory = opened_id(
            scheme
                .openat(0, "archive/sub", O_RDONLY | O_DIRECTORY, 0, &ctx)
                .unwrap(),
        );

        assert_eq!(
            scheme
                .frenameat(directory, "file.txt", directory, "renamed.txt", 0, &ctx)
                .unwrap(),
            0
        );

        let profile = ProfileName::parse("archive").unwrap();
        let backend = scheme.backends.get_mut(&profile).unwrap();
        assert_eq!(
            backend.metadata("/srv/root/sub/renamed.txt").unwrap().size,
            5
        );
        assert_eq!(
            backend.metadata("/srv/root/sub/file.txt"),
            Err(BackendError::NotFound)
        );
    }

    #[test]
    fn rename_unlink_truncate_and_stat_reach_the_remote_backend() {
        let mut scheme = scheme();
        let ctx = context();
        let file = opened_id(
            scheme
                .openat(0, "archive/sub/file.txt", O_RDWR, 0, &ctx)
                .unwrap(),
        );

        scheme.ftruncate(file, 2, &ctx).unwrap();
        assert_eq!(scheme.fsize(file, &ctx).unwrap(), 2);

        let mut stat = Stat::default();
        scheme.fstat(file, &mut stat, &ctx).unwrap();
        assert_eq!(stat.st_size, 2);
        assert_eq!(stat.st_mode & 0o170000, 0o100000);

        assert_eq!(
            scheme
                .frenameat(
                    0,
                    "archive/sub/file.txt",
                    0,
                    "archive/sub/renamed.txt",
                    0,
                    &ctx,
                )
                .unwrap(),
            0
        );
        // An open SFTP handle remains the identity for FSTAT after rename;
        // querying the original pathname here would incorrectly fail.
        assert_eq!(scheme.fsize(file, &ctx).unwrap(), 2);
        let mut renamed_stat = Stat::default();
        scheme.fstat(file, &mut renamed_stat, &ctx).unwrap();
        assert_eq!(renamed_stat.st_size, 2);

        scheme
            .unlinkat(0, "archive/sub/renamed.txt", 0, &ctx)
            .unwrap();
        assert_eq!(
            scheme
                .backends
                .get_mut(&ProfileName::parse("archive").unwrap())
                .unwrap()
                .metadata("/srv/root/sub/renamed.txt"),
            Err(BackendError::NotFound)
        );
    }

    #[test]
    fn close_releases_backend_handle_and_invalidates_scheme_resource() {
        let mut scheme = SftpScheme::new();
        let backend = MemoryBackend::fixture();
        let closed_handles = backend.closed_handles.clone();
        scheme
            .add_profile(
                ProfileMount {
                    name: ProfileName::parse("archive").unwrap(),
                    remote_root: orun_sftp_core::RemoteRoot::parse("/srv/root").unwrap(),
                },
                backend,
            )
            .unwrap();
        let ctx = context();
        let file = opened_id(
            scheme
                .openat(0, "archive/sub/file.txt", O_RDWR, 0, &ctx)
                .unwrap(),
        );
        let backend_handle = scheme
            .handles
            .get(orun_sftp_core::SchemeHandle::from_raw(file as u64))
            .unwrap()
            .backend_handle;

        scheme.on_close(file);

        assert!(scheme
            .handles
            .get(orun_sftp_core::SchemeHandle::from_raw(file as u64))
            .is_err());
        assert_eq!(*closed_handles.lock().unwrap(), vec![backend_handle.0]);
    }
}
