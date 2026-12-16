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
    OpenFileRecord, OpenOptions, OpenResourceRecord, ProfileError, ProfileMount, ProfileName,
    ProfileTable, RemoteDirectoryEntry, RemoteFileSystem, RemoteMetadata, RemoteObjectKind,
    RemotePath, SchemePath,
};
use redox_scheme::{CallerCtx, OpenResult};
use redox_scheme::scheme::SchemeSync;
use syscall::data::Stat;
use syscall::dirent::{DirentBuf, DirentKind, DirEntry};
use syscall::error::{
    Error, Result, EACCES, EBADF, ECONNRESET, EEXIST, EINVAL, EIO, EISDIR, ENOENT, ENOSPC,
    ENOTDIR, EOPNOTSUPP, ETIMEDOUT, EXDEV, EBUSY,
};
use syscall::flag::{
    AT_REMOVEDIR, O_ACCMODE, O_APPEND, O_CREAT, O_DIRECTORY, O_EXCL, O_RDONLY, O_RDWR, O_TRUNC,
    O_WRONLY, O_NONBLOCK,
};
use syscall::schemev2::NewFdFlags;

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
        let directory = self
            .handles
            .get_directory(orun_sftp_core::SchemeHandle::from_raw(handle))
            .map_err(map_handle_error)?;
        let remote = directory
            .path
            .join(path)
            .map_err(|_| Error::new(EINVAL))?;
        Ok(SchemePath::from_parts(directory.profile.clone(), remote))
    }

    fn resolved(&self, path: &SchemePath) -> Result<orun_sftp_core::ResolvedRemotePath> {
        self.profiles.resolve(path).map_err(map_profile_error)
    }

    fn open_directory(
        &mut self,
        profile: ProfileName,
        path: RemotePath,
        absolute_path: &str,
    ) -> Result<OpenResult> {
        let backend = self.backends.get_mut(&profile).ok_or(Error::new(ENOENT))?;
        let entries = backend
            .read_directory(absolute_path)
            .map_err(map_backend_error)?;
        let snapshot = DirectorySnapshot::new(entries).map_err(map_backend_error)?;
        let handle = self
            .handles
            .insert_directory(OpenDirectoryRecord {
                profile,
                path,
                snapshot,
            })
            .map_err(map_handle_error)?;
        Ok(open_result(handle.raw())?)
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
        let (profile, path) = match resource {
            OpenResourceRecord::File(file) => (file.profile.clone(), file.path.clone()),
            OpenResourceRecord::Directory(directory) => {
                (directory.profile.clone(), directory.path.clone())
            }
        };
        let scheme_path = SchemePath::from_parts(profile.clone(), path);
        let resolved = self.resolved(&scheme_path)?;
        self.backends
            .get_mut(&profile)
            .ok_or(Error::new(ENOENT))?
            .metadata(&resolved.remote_path)
            .map_err(map_backend_error)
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
            .map_err(map_handle_error)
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
        let Some(profile) = path.profile().cloned() else {
            return Ok(open_result(0)?);
        };
        let resolved = self.resolved(&path)?;
        if fcntl_flags as usize & O_NONBLOCK != 0 {
            return Err(Error::new(EOPNOTSUPP));
        }
        let access = match flags & O_ACCMODE {
            O_RDONLY => AccessMode::ReadOnly,
            O_WRONLY => AccessMode::WriteOnly,
            O_RDWR => AccessMode::ReadWrite,
            _ => return Err(Error::new(EINVAL)),
        };
        let create = flags & O_CREAT != 0;
        let exclusive = flags & O_EXCL != 0;
        let truncate = flags & O_TRUNC != 0;
        let append = flags & O_APPEND != 0;
        if exclusive && !create || truncate && !access.can_write() {
            return Err(Error::new(EINVAL));
        }
        let options = OpenOptions {
            create,
            exclusive,
            truncate,
            append,
        };

        let backend = self.backends.get_mut(&profile).ok_or(Error::new(ENOENT))?;
        let metadata = match backend.metadata(&resolved.remote_path) {
            Ok(metadata) => Some(metadata),
            Err(BackendError::NotFound) if create => None,
            Err(error) => return Err(map_backend_error(error)),
        };

        if let Some(metadata) = metadata {
            if exclusive && create {
                return Err(Error::new(EEXIST));
            }
            if metadata.kind == RemoteObjectKind::Directory {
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
        } else if !create {
            return Err(Error::new(ENOENT));
        }

        if flags & O_DIRECTORY != 0 {
            return Err(Error::new(ENOTDIR));
        }
        let backend_handle = backend
            .open(&resolved.remote_path, access, options)
            .map_err(map_backend_error)?;
        let handle = self
            .handles
            .insert(OpenFileRecord {
                profile,
                path: path.remote_path().clone(),
                backend_handle,
                access,
                append,
            })
            .map_err(map_handle_error)?;
        open_result(handle.raw())
    }
}

impl Default for SftpScheme {
    fn default() -> Self {
        Self::new()
    }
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
        let path = self.resolve_at(fd, path)?;
        self.open_at_path(path, flags, fcntl_flags)
    }

    fn unlinkat(&mut self, fd: usize, path: &str, flags: usize, _ctx: &CallerCtx) -> Result<()> {
        let path = self.resolve_at(fd, path)?;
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
        let record = self
            .handles
            .get(orun_sftp_core::SchemeHandle::from_raw(handle))
            .map_err(map_handle_error)?
            .clone();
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
        let record = self
            .handles
            .get(orun_sftp_core::SchemeHandle::from_raw(handle))
            .map_err(map_handle_error)?
            .clone();
        if !record.access.can_write() {
            return Err(Error::new(EACCES));
        }
        let resolved = self.resolved(&SchemePath::from_parts(
            record.profile.clone(),
            record.path.clone(),
        ))?;
        let backend = self.backends.get_mut(&record.profile).ok_or(Error::new(ENOENT))?;
        let write_offset = if record.append {
            backend
                .metadata(&resolved.remote_path)
                .map_err(map_backend_error)?
                .size
        } else {
            offset
        };
        backend
            .write(record.backend_handle, write_offset, buf)
            .map_err(map_backend_error)
    }

    fn fsize(&mut self, id: usize, _ctx: &CallerCtx) -> Result<u64> {
        if id == 0 {
            return Ok(self.profiles.len() as u64);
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

    fn frenameat(
        &mut self,
        old_dir: usize,
        old_path: &str,
        new_dir: usize,
        new_path: &str,
        flags: u32,
        _ctx: &CallerCtx,
    ) -> Result<usize> {
        if flags != 0 {
            return Err(Error::new(EOPNOTSUPP));
        }
        let old = self.resolve_at(old_dir, old_path)?;
        let new = self.resolve_at(new_dir, new_path)?;
        let old_resolved = self.resolved(&old)?;
        let new_resolved = self.resolved(&new)?;
        if old_resolved.profile != new_resolved.profile {
            return Err(Error::new(EXDEV));
        }
        if old.remote_path().is_root() || new.remote_path().is_root() {
            return Err(Error::new(EBUSY));
        }
        self.backends
            .get_mut(&old_resolved.profile)
            .ok_or(Error::new(ENOENT))?
            .rename(&old_resolved.remote_path, &new_resolved.remote_path)
            .map_err(map_backend_error)?;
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
