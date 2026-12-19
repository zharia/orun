//! Transport-independent path handling for the outbound Redox SFTP scheme.
//!
//! This crate deliberately contains no SSH client, listener, host filesystem
//! access, or server implementation. It parses paths delivered to the local
//! Redox scheme and confines their lexical resolution to a configured remote
//! root. Remote symlink confinement remains the responsibility of the SFTP
//! adapter/backend and must be enforced against the remote server.

use std::error::Error;
use std::fmt;

/// A validated profile identifier from the first component below
/// /scheme/sftp/.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ProfileName(String);

impl ProfileName {
    pub fn parse(value: &str) -> Result<Self, PathError> {
        if value.is_empty()
            || value == "."
            || value == ".."
            || !value
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
        {
            return Err(PathError::InvalidProfile);
        }

        Ok(Self(value.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A path relative to a profile's configured remote root.
#[derive(Clone, Debug, Default, Eq, Hash, PartialEq)]
pub struct RemotePath {
    components: Vec<String>,
}

impl RemotePath {
    fn from_components(components: Vec<String>) -> Self {
        Self { components }
    }

    pub fn as_relative_str(&self) -> String {
        self.components.join("/")
    }

    pub fn is_root(&self) -> bool {
        self.components.is_empty()
    }

    pub fn components(&self) -> impl ExactSizeIterator<Item = &str> {
        self.components.iter().map(String::as_str)
    }

    /// Parse a path that is relative to a profile's remote root.
    ///
    /// Repeated separators and single-dot components are normalized. Dot-dot
    /// components and NUL bytes are rejected rather than interpreted remotely.
    pub fn parse_relative(value: &str) -> Result<Self, PathError> {
        if value.contains('\0') {
            return Err(PathError::InvalidPath);
        }

        let mut components = Vec::new();
        for component in value.split('/') {
            if component.is_empty() {
                continue;
            }
            if component == "." {
                continue;
            }
            if component == ".." {
                return Err(PathError::PathTraversal);
            }
            components.push(component.to_owned());
        }
        Ok(Self { components })
    }

    /// Append a validated relative path to this directory path.
    pub fn join(&self, relative: &str) -> Result<Self, PathError> {
        let child = Self::parse_relative(relative)?;
        let mut components = self.components.clone();
        components.extend(child.components);
        Ok(Self { components })
    }

    /// Return the parent path, or None when this path is the profile root.
    pub fn parent(&self) -> Option<Self> {
        if self.components.is_empty() {
            return None;
        }
        let mut components = self.components.clone();
        components.pop();
        Some(Self { components })
    }

    /// Return the final component, or None when this path is the profile root.
    pub fn file_name(&self) -> Option<&str> {
        self.components.last().map(String::as_str)
    }
}

/// A validated absolute remote root. This is a remote SFTP path, never a path
/// on the local Redox machine.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RemoteRoot(String);

impl RemoteRoot {
    pub fn parse(value: &str) -> Result<Self, PathError> {
        if !value.starts_with('/') || value.contains('\0') {
            return Err(PathError::InvalidRemoteRoot);
        }

        let mut components = Vec::new();
        for component in value.split('/') {
            if component.is_empty() {
                continue;
            }
            if component == "." || component == ".." {
                return Err(PathError::PathTraversal);
            }
            components.push(component);
        }

        let normalized = if components.is_empty() {
            "/".to_owned()
        } else {
            format!("/{}", components.join("/"))
        };

        Ok(Self(normalized))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Lexically resolve a profile-relative path beneath this remote root.
    ///
    /// This prevents dot/dotdot traversal in the scheme path. It does not, by
    /// itself, prevent a remote symlink from escaping the root; the transport
    /// adapter must enforce that policy using remote metadata/realpath rules.
    pub fn resolve(&self, path: &RemotePath) -> String {
        if path.is_root() {
            return self.0.clone();
        }

        if self.0 == "/" {
            format!("/{}", path.as_relative_str())
        } else {
            format!("{}/{}", self.0, path.as_relative_str())
        }
    }
}

/// A path after the scheme name. The first component selects a profile;
/// remaining components are relative to that profile's configured remote root.
/// An empty path denotes the scheme root.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SchemePath {
    profile: Option<ProfileName>,
    remote_path: RemotePath,
}

impl SchemePath {
    pub fn parse(path: &str) -> Result<Self, PathError> {
        if path.contains('\0') {
            return Err(PathError::InvalidPath);
        }

        let components: Vec<&str> = path
            .split('/')
            .filter(|part| !part.is_empty() && *part != ".")
            .collect();
        if components.is_empty() {
            return Ok(Self {
                profile: None,
                remote_path: RemotePath::default(),
            });
        }

        let profile = ProfileName::parse(components[0])?;
        let mut remote_components = Vec::with_capacity(components.len().saturating_sub(1));
        for component in components.iter().skip(1) {
            if *component == ".." {
                return Err(PathError::PathTraversal);
            }
            remote_components.push((*component).to_owned());
        }

        Ok(Self {
            profile: Some(profile),
            remote_path: RemotePath::from_components(remote_components),
        })
    }

    /// Construct a scheme path from an already-validated profile and relative path.
    /// This is used when resolving openat relative to an open directory resource.
    pub fn from_parts(profile: ProfileName, remote_path: RemotePath) -> Self {
        Self {
            profile: Some(profile),
            remote_path,
        }
    }

    pub fn profile(&self) -> Option<&ProfileName> {
        self.profile.as_ref()
    }

    pub fn remote_path(&self) -> &RemotePath {
        &self.remote_path
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PathError {
    InvalidProfile,
    InvalidPath,
    InvalidRemoteRoot,
    PathTraversal,
}

impl fmt::Display for PathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::InvalidProfile => "invalid SFTP profile name",
            Self::InvalidPath => "invalid SFTP scheme path",
            Self::InvalidRemoteRoot => "remote root must be an absolute remote path",
            Self::PathTraversal => "path traversal is not permitted",
        };
        f.write_str(message)
    }
}

impl Error for PathError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_path_is_scheme_root() {
        let parsed = SchemePath::parse("").unwrap();
        assert!(parsed.profile().is_none());
        assert!(parsed.remote_path().is_root());
    }

    #[test]
    fn parses_profile_and_remote_path() {
        let parsed = SchemePath::parse("/builds/agent/src/main.rs").unwrap();
        assert_eq!(parsed.profile().unwrap().as_str(), "builds");
        assert_eq!(parsed.remote_path().as_relative_str(), "agent/src/main.rs");
    }

    #[test]
    fn profile_only_selects_remote_root() {
        let parsed = SchemePath::parse("archive").unwrap();
        assert_eq!(parsed.profile().unwrap().as_str(), "archive");
        assert!(parsed.remote_path().is_root());
    }

    #[test]
    fn relative_paths_join_open_directory_without_escape() {
        let base = RemotePath::parse_relative("team/project").unwrap();
        let child = base.join("src//main.rs").unwrap();
        assert_eq!(child.as_relative_str(), "team/project/src/main.rs");
        assert_eq!(child.file_name(), Some("main.rs"));
        assert_eq!(
            child.parent().unwrap().as_relative_str(),
            "team/project/src"
        );
        assert_eq!(RemotePath::parse_relative("").unwrap().parent(), None);
    }

    #[test]
    fn relative_path_join_normalizes_dot_and_rejects_traversal_and_nul() {
        let base = RemotePath::parse_relative("team/project").unwrap();
        assert_eq!(base.join("../secrets"), Err(PathError::PathTraversal));
        assert_eq!(
            base.join("./child/./file").unwrap().as_relative_str(),
            "team/project/child/file"
        );
        assert_eq!(
            base.join(".").unwrap().as_relative_str(),
            "team/project"
        );
        assert_eq!(base.join("child\0name"), Err(PathError::InvalidPath));
    }

    #[test]
    fn scheme_path_can_be_reconstructed_from_open_directory_context() {
        let profile = ProfileName::parse("archive").unwrap();
        let remote = RemotePath::parse_relative("reports/2026").unwrap();
        let path = SchemePath::from_parts(profile, remote);
        assert_eq!(path.profile().unwrap().as_str(), "archive");
        assert_eq!(path.remote_path().as_relative_str(), "reports/2026");
    }

    #[test]
    fn normalizes_dot_and_rejects_dotdot_components() {
        assert_eq!(
            SchemePath::parse("profile/../etc/passwd"),
            Err(PathError::PathTraversal)
        );
        let parsed = SchemePath::parse("./profile/./file").unwrap();
        assert_eq!(parsed.profile().unwrap().as_str(), "profile");
        assert_eq!(parsed.remote_path().as_relative_str(), "file");
        assert!(SchemePath::parse(".").unwrap().profile().is_none());
    }

    #[test]
    fn rejects_invalid_profile_names() {
        for name in ["", ".", "..", "two words", "profile/name", "profile\\name"] {
            assert_eq!(ProfileName::parse(name), Err(PathError::InvalidProfile));
        }
    }

    #[test]
    fn rejects_nul_in_paths() {
        assert_eq!(
            SchemePath::parse("profile/file\0name"),
            Err(PathError::InvalidPath)
        );
    }

    #[test]
    fn normalizes_remote_root_without_allowing_traversal() {
        let root = RemoteRoot::parse("/srv/sftp//projects/").unwrap();
        assert_eq!(root.as_str(), "/srv/sftp/projects");
        assert_eq!(
            root.resolve(&SchemePath::parse("profile/work/repo").unwrap().remote_path),
            "/srv/sftp/projects/work/repo"
        );
    }

    #[test]
    fn root_remote_directory_resolves_without_double_slash() {
        let root = RemoteRoot::parse("/").unwrap();
        let path = SchemePath::parse("profile/file.txt").unwrap();
        assert_eq!(root.resolve(path.remote_path()), "/file.txt");
    }

    #[test]
    fn rejects_relative_or_traversing_remote_roots() {
        assert_eq!(
            RemoteRoot::parse("srv/data"),
            Err(PathError::InvalidRemoteRoot)
        );
        assert_eq!(
            RemoteRoot::parse("/srv/../etc"),
            Err(PathError::PathTraversal)
        );
    }
}

/// Access requested when opening a remote file.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AccessMode {
    ReadOnly,
    WriteOnly,
    ReadWrite,
}

impl AccessMode {
    pub fn can_read(self) -> bool {
        matches!(self, Self::ReadOnly | Self::ReadWrite)
    }

    pub fn can_write(self) -> bool {
        matches!(self, Self::WriteOnly | Self::ReadWrite)
    }
}

/// Options that the Redox scheme adapter translates from its open flags.
/// Unsupported flag combinations must be rejected by the adapter rather than
/// silently weakened.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OpenOptions {
    pub create: bool,
    pub exclusive: bool,
    pub truncate: bool,
    pub append: bool,
    /// POSIX permission bits supplied with O_CREAT (Redox packs these into
    /// the low twelve bits of the open flags).
    pub mode: u32,
}

impl Default for OpenOptions {
    fn default() -> Self {
        Self {
            create: false,
            exclusive: false,
            truncate: false,
            append: false,
            mode: 0o644,
        }
    }
}

/// Stable identity returned by a remote backend for an opened file or directory.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct BackendHandle(pub u64);

/// Opaque handle exposed by this scheme provider to Redox callers.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct SchemeHandle(u64);

impl SchemeHandle {
    pub fn raw(self) -> u64 {
        self.0
    }
}
impl SchemeHandle {
    pub fn from_raw(raw: u64) -> Self {
        Self(raw)
    }
}

/// The object kind returned by remote SFTP metadata.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RemoteObjectKind {
    File,
    Directory,
    Symlink,
    Other,
}

/// Minimal metadata required to implement stat/fstat and directory traversal.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RemoteMetadata {
    pub kind: RemoteObjectKind,
    pub size: u64,
    pub mode: u32,
}

/// One child returned by a remote directory listing.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RemoteDirectoryEntry {
    pub name: String,
    pub metadata: RemoteMetadata,
}

/// A validated, immutable snapshot of one remote directory listing.
///
/// SFTP directory enumeration is a sequence of protocol responses, whereas
/// Redox getdents uses caller-visible offsets. Snapshotting the listing gives
/// the adapter stable offset semantics even if the remote directory changes
/// while a process is iterating it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DirectorySnapshot {
    entries: Vec<RemoteDirectoryEntry>,
}

impl DirectorySnapshot {
    pub fn new(mut entries: Vec<RemoteDirectoryEntry>) -> Result<Self, BackendError> {
        // Some SFTP servers include these conventional entries in READDIR;
        // the adapter synthesizes them with local directory semantics.
        entries.retain(|entry| entry.name != "." && entry.name != "..");

        let mut names = std::collections::HashSet::with_capacity(entries.len());
        for entry in &entries {
            if entry.name.is_empty() || entry.name.contains('/') || entry.name.contains('\0') {
                return Err(BackendError::InvalidInput);
            }
            if !names.insert(entry.name.as_str()) {
                return Err(BackendError::InvalidInput);
            }
        }

        Ok(Self { entries })
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Return a stable page using an entry-index cookie.
    ///
    /// Offsets beyond the snapshot are rejected instead of silently wrapping
    /// or restarting enumeration. The returned next_offset is suitable for
    /// the next getdents request.
    pub fn page(&self, offset: u64, max_entries: usize) -> Result<DirectoryPage, BackendError> {
        let start = usize::try_from(offset).map_err(|_| BackendError::InvalidInput)?;
        if start > self.entries.len() {
            return Err(BackendError::InvalidInput);
        }

        let end = start
            .checked_add(max_entries)
            .unwrap_or(usize::MAX)
            .min(self.entries.len());
        let entries = self.entries[start..end].to_vec();
        let next_offset = u64::try_from(end).map_err(|_| BackendError::InvalidInput)?;

        Ok(DirectoryPage {
            entries,
            next_offset,
            eof: end == self.entries.len(),
        })
    }
}

/// One page from a stable directory snapshot.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DirectoryPage {
    pub entries: Vec<RemoteDirectoryEntry>,
    pub next_offset: u64,
    pub eof: bool,
}

/// Backend errors are deliberately transport-neutral. The Redox adapter maps
/// these to syscall errno values; SSH/SFTP implementations map protocol and
/// transport failures into this type.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BackendError {
    NotFound,
    AlreadyExists,
    NotDirectory,
    IsDirectory,
    PermissionDenied,
    InvalidHandle,
    Unsupported,
    TimedOut,
    Disconnected,
    NoSpace,
    InvalidInput,
    Other,
}

/// Synchronous remote filesystem contract for a single SFTP profile.
///
/// Implementations must enforce the profile's remote-root boundary after
/// resolving remote symlinks. Lexical path validation in this crate alone
/// cannot provide that guarantee. Implementations must also bound all network
/// operations; the eventual Redox scheme adapter must not hold a global lock
/// while performing network I/O.
pub trait RemoteFileSystem {
    fn open(
        &mut self,
        path: &str,
        access: AccessMode,
        options: OpenOptions,
    ) -> Result<BackendHandle, BackendError>;

    fn close(&mut self, handle: BackendHandle) -> Result<(), BackendError>;

    fn read(
        &mut self,
        handle: BackendHandle,
        offset: u64,
        buffer: &mut [u8],
    ) -> Result<usize, BackendError>;

    fn write(
        &mut self,
        handle: BackendHandle,
        offset: u64,
        buffer: &[u8],
    ) -> Result<usize, BackendError>;

    fn metadata(&mut self, path: &str) -> Result<RemoteMetadata, BackendError>;

    /// Return target metadata after following remote symlinks.
    ///
    /// Backends that distinguish lstat from stat should override this method.
    /// The default preserves compatibility with simple in-memory backends.
    fn metadata_follow(&mut self, path: &str) -> Result<RemoteMetadata, BackendError> {
        self.metadata(path)
    }

    /// Return final-component metadata without following a symlink.
    ///
    /// The default preserves the backend's existing confinement policy.
    fn metadata_nofollow(&mut self, path: &str) -> Result<RemoteMetadata, BackendError> {
        self.metadata(path)
    }

    /// Return metadata for an already-open file handle (SFTP FSTAT semantics).
    fn metadata_handle(&mut self, handle: BackendHandle) -> Result<RemoteMetadata, BackendError>;

    fn read_directory(&mut self, path: &str) -> Result<Vec<RemoteDirectoryEntry>, BackendError>;

    fn remove_file(&mut self, path: &str) -> Result<(), BackendError>;

    fn create_directory(&mut self, path: &str, mode: u32) -> Result<(), BackendError>;

    fn remove_directory(&mut self, path: &str) -> Result<(), BackendError>;

    /// Rename a remote entry, optionally replacing an existing destination.
    fn rename(&mut self, from: &str, to: &str, replace_existing: bool) -> Result<(), BackendError>;

    fn set_len(&mut self, handle: BackendHandle, len: u64) -> Result<(), BackendError>;

    fn sync(&mut self, handle: BackendHandle) -> Result<(), BackendError>;
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OpenFileRecord {
    pub profile: ProfileName,
    pub path: RemotePath,
    pub backend_handle: BackendHandle,
    pub access: AccessMode,
    pub append: bool,
}

/// A directory resource retains the listing snapshot used by getdents.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OpenDirectoryRecord {
    pub profile: ProfileName,
    pub path: RemotePath,
    pub snapshot: DirectorySnapshot,
}

/// A metadata-only resource opened with Redox O_STAT/O_PATH.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OpenStatRecord {
    pub profile: ProfileName,
    pub path: RemotePath,
    pub metadata: RemoteMetadata,
}

/// A Redox-visible resource can represent a file, directory, or metadata-only path.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OpenResourceRecord {
    File(OpenFileRecord),
    Directory(OpenDirectoryRecord),
    Stat(OpenStatRecord),
}

/// A checked mapping from Redox-visible resource IDs to backend resources.
///
/// File and directory resources share one monotonically allocated ID space.
/// IDs are never reused during this table's lifetime, so a closed or unknown
/// ID cannot accidentally address a later resource.
#[derive(Debug)]
pub struct HandleTable {
    next_id: Option<u64>,
    records: std::collections::HashMap<SchemeHandle, OpenResourceRecord>,
}

impl Default for HandleTable {
    fn default() -> Self {
        Self::new()
    }
}

impl HandleTable {
    pub fn new() -> Self {
        Self {
            next_id: Some(1),
            records: std::collections::HashMap::new(),
        }
    }

    pub fn insert(&mut self, record: OpenFileRecord) -> Result<SchemeHandle, HandleError> {
        self.insert_resource(OpenResourceRecord::File(record))
    }

    pub fn insert_directory(
        &mut self,
        record: OpenDirectoryRecord,
    ) -> Result<SchemeHandle, HandleError> {
        self.insert_resource(OpenResourceRecord::Directory(record))
    }

    pub fn insert_stat(&mut self, record: OpenStatRecord) -> Result<SchemeHandle, HandleError> {
        self.insert_resource(OpenResourceRecord::Stat(record))
    }

    fn insert_resource(&mut self, record: OpenResourceRecord) -> Result<SchemeHandle, HandleError> {
        let id = self.next_id.ok_or(HandleError::Exhausted)?;
        self.next_id = id.checked_add(1);
        let handle = SchemeHandle(id);
        self.records.insert(handle, record);
        Ok(handle)
    }

    pub fn get_resource(&self, handle: SchemeHandle) -> Result<&OpenResourceRecord, HandleError> {
        self.records.get(&handle).ok_or(HandleError::Invalid)
    }

    pub fn get(&self, handle: SchemeHandle) -> Result<&OpenFileRecord, HandleError> {
        match self.records.get(&handle).ok_or(HandleError::Invalid)? {
            OpenResourceRecord::File(record) => Ok(record),
            OpenResourceRecord::Directory(_) | OpenResourceRecord::Stat(_) => {
                Err(HandleError::WrongKind)
            }
        }
    }

    pub fn get_mut(&mut self, handle: SchemeHandle) -> Result<&mut OpenFileRecord, HandleError> {
        match self.records.get_mut(&handle).ok_or(HandleError::Invalid)? {
            OpenResourceRecord::File(record) => Ok(record),
            OpenResourceRecord::Directory(_) | OpenResourceRecord::Stat(_) => {
                Err(HandleError::WrongKind)
            }
        }
    }

    pub fn get_directory(&self, handle: SchemeHandle) -> Result<&OpenDirectoryRecord, HandleError> {
        match self.records.get(&handle).ok_or(HandleError::Invalid)? {
            OpenResourceRecord::Directory(record) => Ok(record),
            OpenResourceRecord::File(_) | OpenResourceRecord::Stat(_) => {
                Err(HandleError::WrongKind)
            }
        }
    }

    pub fn remove(&mut self, handle: SchemeHandle) -> Result<OpenFileRecord, HandleError> {
        match self.records.get(&handle).ok_or(HandleError::Invalid)? {
            OpenResourceRecord::File(_) => {}
            OpenResourceRecord::Directory(_) | OpenResourceRecord::Stat(_) => {
                return Err(HandleError::WrongKind);
            }
        }
        match self.records.remove(&handle).ok_or(HandleError::Invalid)? {
            OpenResourceRecord::File(record) => Ok(record),
            OpenResourceRecord::Directory(_) | OpenResourceRecord::Stat(_) => {
                unreachable!("resource kind checked before removal")
            }
        }
    }

    pub fn remove_directory(
        &mut self,
        handle: SchemeHandle,
    ) -> Result<OpenDirectoryRecord, HandleError> {
        match self.records.get(&handle).ok_or(HandleError::Invalid)? {
            OpenResourceRecord::Directory(_) => {}
            OpenResourceRecord::File(_) | OpenResourceRecord::Stat(_) => {
                return Err(HandleError::WrongKind);
            }
        }
        match self.records.remove(&handle).ok_or(HandleError::Invalid)? {
            OpenResourceRecord::Directory(record) => Ok(record),
            OpenResourceRecord::File(_) | OpenResourceRecord::Stat(_) => {
                unreachable!("resource kind checked before removal")
            }
        }
    }

    pub fn remove_resource(
        &mut self,
        handle: SchemeHandle,
    ) -> Result<OpenResourceRecord, HandleError> {
        self.records.remove(&handle).ok_or(HandleError::Invalid)
    }

    pub fn len(&self) -> usize {
        self.records.len()
    }

    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HandleError {
    Invalid,
    WrongKind,
    Exhausted,
}

impl fmt::Display for HandleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid => f.write_str("invalid or closed SFTP scheme handle"),
            Self::WrongKind => f.write_str("SFTP scheme handle has the wrong resource kind"),
            Self::Exhausted => f.write_str("SFTP scheme handle identifier space exhausted"),
        }
    }
}

impl Error for HandleError {}

#[cfg(test)]
mod handle_tests {
    use super::*;

    fn record(path: &str, backend_id: u64) -> OpenFileRecord {
        OpenFileRecord {
            profile: ProfileName::parse("test").unwrap(),
            path: SchemePath::parse(&format!("test/{path}"))
                .unwrap()
                .remote_path()
                .clone(),
            backend_handle: BackendHandle(backend_id),
            access: AccessMode::ReadWrite,
            append: false,
        }
    }

    #[test]
    fn default_handle_table_reserves_zero_for_scheme_root() {
        let mut handles = HandleTable::default();
        let handle = handles.insert(record("first", 1)).unwrap();
        assert_eq!(handle.raw(), 1);
    }

    #[test]
    fn handle_identifier_exhaustion_does_not_wrap() {
        let mut handles = HandleTable::new();
        handles.next_id = Some(u64::MAX);
        let last = handles.insert(record("last", 1)).unwrap();
        assert_eq!(last.raw(), u64::MAX);
        assert_eq!(
            handles.insert(record("overflow", 2)),
            Err(HandleError::Exhausted)
        );
    }

    #[test]
    fn allocates_distinct_monotonic_handles() {
        let mut handles = HandleTable::new();
        let first = handles.insert(record("one", 10)).unwrap();
        let second = handles.insert(record("two", 11)).unwrap();
        assert_ne!(first, second);
        assert!(second.raw() > first.raw());
        assert_eq!(handles.len(), 2);
    }

    #[test]
    fn rejects_closed_and_unknown_handles() {
        let mut handles = HandleTable::new();
        let handle = handles.insert(record("one", 10)).unwrap();
        assert_eq!(
            handles.remove(handle).unwrap().backend_handle,
            BackendHandle(10)
        );
        assert_eq!(handles.get(handle), Err(HandleError::Invalid));
        assert_eq!(handles.remove(handle), Err(HandleError::Invalid));
        assert_eq!(handles.get(SchemeHandle(999)), Err(HandleError::Invalid));
    }

    #[test]
    fn file_and_directory_handles_share_one_identifier_space() {
        let mut handles = HandleTable::new();
        let file = handles.insert(record("file", 10)).unwrap();
        let directory = handles
            .insert_directory(OpenDirectoryRecord {
                profile: ProfileName::parse("test").unwrap(),
                path: SchemePath::parse("test/dir").unwrap().remote_path().clone(),
                snapshot: DirectorySnapshot::new(Vec::new()).unwrap(),
            })
            .unwrap();

        assert_eq!(file.raw(), 1);
        assert_eq!(directory.raw(), 2);
        assert_eq!(handles.get(file).unwrap().backend_handle, BackendHandle(10));
        assert_eq!(handles.get(directory), Err(HandleError::WrongKind));
        assert!(handles.get_directory(directory).is_ok());
        assert_eq!(handles.remove(directory), Err(HandleError::WrongKind));
        assert!(handles.remove_directory(directory).is_ok());
        assert_eq!(handles.len(), 1);
    }

    #[test]
    fn access_mode_capabilities_are_explicit() {
        assert!(AccessMode::ReadOnly.can_read());
        assert!(!AccessMode::ReadOnly.can_write());
        assert!(!AccessMode::WriteOnly.can_read());
        assert!(AccessMode::WriteOnly.can_write());
        assert!(AccessMode::ReadWrite.can_read());
        assert!(AccessMode::ReadWrite.can_write());
    }

    #[test]
    fn open_options_default_to_non_mutating_open() {
        assert_eq!(
            OpenOptions::default(),
            OpenOptions {
                create: false,
                exclusive: false,
                truncate: false,
                append: false,
                mode: 0o644,
            }
        );
    }
}

/// A configured remote root for one named SFTP connection profile.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProfileMount {
    pub name: ProfileName,
    pub remote_root: RemoteRoot,
}

/// A resolved path retains the profile identity as well as the absolute path
/// on the remote server. It must never be interpreted as a local path.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedRemotePath {
    pub profile: ProfileName,
    pub remote_path: String,
}

#[derive(Debug, Default)]
pub struct ProfileTable {
    profiles: std::collections::HashMap<ProfileName, RemoteRoot>,
}

impl ProfileTable {
    pub fn new() -> Self {
        Self {
            profiles: std::collections::HashMap::new(),
        }
    }

    pub fn insert(&mut self, mount: ProfileMount) -> Result<(), ProfileError> {
        if self.profiles.contains_key(&mount.name) {
            return Err(ProfileError::Duplicate);
        }
        self.profiles.insert(mount.name, mount.remote_root);
        Ok(())
    }

    pub fn resolve(&self, path: &SchemePath) -> Result<ResolvedRemotePath, ProfileError> {
        let profile = path.profile().ok_or(ProfileError::ProfileRequired)?;
        let root = self.profiles.get(profile).ok_or(ProfileError::Unknown)?;
        Ok(ResolvedRemotePath {
            profile: profile.clone(),
            remote_path: root.resolve(path.remote_path()),
        })
    }

    pub fn contains(&self, profile: &ProfileName) -> bool {
        self.profiles.contains_key(profile)
    }

    /// Return configured profile names in deterministic lexical order.
    pub fn names(&self) -> Vec<ProfileName> {
        let mut names: Vec<_> = self.profiles.keys().cloned().collect();
        names.sort();
        names
    }

    pub fn len(&self) -> usize {
        self.profiles.len()
    }

    pub fn is_empty(&self) -> bool {
        self.profiles.is_empty()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProfileError {
    ProfileRequired,
    Unknown,
    Duplicate,
}

impl fmt::Display for ProfileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ProfileRequired => f.write_str("SFTP profile component is required"),
            Self::Unknown => f.write_str("unknown SFTP profile"),
            Self::Duplicate => f.write_str("SFTP profile is already configured"),
        }
    }
}

impl Error for ProfileError {}

#[cfg(test)]
mod profile_tests {
    use super::*;

    fn mount(name: &str, root: &str) -> ProfileMount {
        ProfileMount {
            name: ProfileName::parse(name).unwrap(),
            remote_root: RemoteRoot::parse(root).unwrap(),
        }
    }

    #[test]
    fn resolves_scheme_path_through_profile_root() {
        let mut profiles = ProfileTable::new();
        profiles.insert(mount("builds", "/srv/ci")).unwrap();
        let path = SchemePath::parse("builds/agent/workspace").unwrap();
        let resolved = profiles.resolve(&path).unwrap();
        assert_eq!(resolved.profile.as_str(), "builds");
        assert_eq!(resolved.remote_path, "/srv/ci/agent/workspace");
    }

    #[test]
    fn profile_names_are_enumerated_in_stable_order() {
        let mut profiles = ProfileTable::new();
        profiles.insert(mount("zeta", "/srv/zeta")).unwrap();
        profiles.insert(mount("alpha", "/srv/alpha")).unwrap();
        profiles.insert(mount("middle", "/srv/middle")).unwrap();

        assert_eq!(
            profiles
                .names()
                .iter()
                .map(ProfileName::as_str)
                .collect::<Vec<_>>(),
            vec!["alpha", "middle", "zeta"]
        );
    }

    #[test]
    fn rejects_unknown_profiles() {
        let profiles = ProfileTable::new();
        let path = SchemePath::parse("missing/file").unwrap();
        assert_eq!(profiles.resolve(&path), Err(ProfileError::Unknown));
    }

    #[test]
    fn rejects_scheme_root_without_profile_for_file_resolution() {
        let profiles = ProfileTable::new();
        let path = SchemePath::parse("").unwrap();
        assert_eq!(profiles.resolve(&path), Err(ProfileError::ProfileRequired));
    }

    #[test]
    fn rejects_duplicate_profile_names() {
        let mut profiles = ProfileTable::new();
        profiles.insert(mount("archive", "/srv/archive")).unwrap();
        assert_eq!(
            profiles.insert(mount("archive", "/srv/other")),
            Err(ProfileError::Duplicate)
        );
        assert_eq!(profiles.len(), 1);
        let path = SchemePath::parse("archive/file").unwrap();
        assert_eq!(
            profiles.resolve(&path).unwrap().remote_path,
            "/srv/archive/file"
        );
    }
}

#[cfg(test)]
mod directory_snapshot_tests {
    use super::*;

    fn entry(name: &str) -> RemoteDirectoryEntry {
        RemoteDirectoryEntry {
            name: name.to_owned(),
            metadata: RemoteMetadata {
                kind: RemoteObjectKind::File,
                size: 1,
                mode: 0o600,
            },
        }
    }

    #[test]
    fn directory_pages_have_stable_index_cookies() {
        let snapshot = DirectorySnapshot::new(vec![entry("a"), entry("b"), entry("c")]).unwrap();

        let first = snapshot.page(0, 2).unwrap();
        assert_eq!(
            first
                .entries
                .iter()
                .map(|item| item.name.as_str())
                .collect::<Vec<_>>(),
            vec!["a", "b"]
        );
        assert_eq!(first.next_offset, 2);
        assert!(!first.eof);

        let second = snapshot.page(first.next_offset, 2).unwrap();
        assert_eq!(
            second
                .entries
                .iter()
                .map(|item| item.name.as_str())
                .collect::<Vec<_>>(),
            vec!["c"]
        );
        assert_eq!(second.next_offset, 3);
        assert!(second.eof);
    }

    #[test]
    fn directory_snapshot_filters_server_dot_entries() {
        let snapshot =
            DirectorySnapshot::new(vec![entry("."), entry(".."), entry("visible")]).unwrap();
        assert_eq!(snapshot.len(), 1);
        assert_eq!(snapshot.page(0, 8).unwrap().entries, vec![entry("visible")]);
    }

    #[test]
    fn directory_snapshot_rejects_invalid_or_duplicate_names() {
        for entries in [
            vec![entry("")],
            vec![entry("nested/name")],
            vec![entry("nul\0name")],
            vec![entry("duplicate"), entry("duplicate")],
        ] {
            assert_eq!(
                DirectorySnapshot::new(entries),
                Err(BackendError::InvalidInput)
            );
        }
    }

    #[test]
    fn directory_snapshot_rejects_offsets_beyond_eof() {
        let snapshot = DirectorySnapshot::new(vec![entry("only")]).unwrap();
        assert_eq!(snapshot.page(2, 1), Err(BackendError::InvalidInput));
        assert_eq!(
            snapshot.page(1, 1).unwrap(),
            DirectoryPage {
                entries: Vec::new(),
                next_offset: 1,
                eof: true,
            }
        );
    }
}

#[cfg(test)]
mod backend_contract_tests {
    use super::*;
    use std::collections::HashMap;

    #[derive(Default)]
    struct FakeRemoteFileSystem {
        files: HashMap<String, Vec<u8>>,
        handles: HashMap<BackendHandle, (String, AccessMode)>,
        next_handle: u64,
    }

    impl RemoteFileSystem for FakeRemoteFileSystem {
        fn open(
            &mut self,
            path: &str,
            access: AccessMode,
            options: OpenOptions,
        ) -> Result<BackendHandle, BackendError> {
            let exists = self.files.contains_key(path);
            if exists && options.create && options.exclusive {
                return Err(BackendError::AlreadyExists);
            }
            if !exists && !options.create {
                return Err(BackendError::NotFound);
            }
            if options.truncate && !access.can_write() {
                return Err(BackendError::PermissionDenied);
            }
            let file = self.files.entry(path.to_owned()).or_default();
            if options.truncate {
                file.clear();
            }

            self.next_handle = self.next_handle.checked_add(1).ok_or(BackendError::Other)?;
            let handle = BackendHandle(self.next_handle);
            self.handles.insert(handle, (path.to_owned(), access));
            Ok(handle)
        }

        fn close(&mut self, handle: BackendHandle) -> Result<(), BackendError> {
            self.handles
                .remove(&handle)
                .map(|_| ())
                .ok_or(BackendError::InvalidHandle)
        }

        fn read(
            &mut self,
            handle: BackendHandle,
            offset: u64,
            buffer: &mut [u8],
        ) -> Result<usize, BackendError> {
            let (path, access) = self
                .handles
                .get(&handle)
                .ok_or(BackendError::InvalidHandle)?;
            if !access.can_read() {
                return Err(BackendError::PermissionDenied);
            }
            let file = self.files.get(path).ok_or(BackendError::NotFound)?;
            let start = usize::try_from(offset).map_err(|_| BackendError::InvalidInput)?;
            if start >= file.len() {
                return Ok(0);
            }
            let count = buffer.len().min(file.len() - start);
            buffer[..count].copy_from_slice(&file[start..start + count]);
            Ok(count)
        }

        fn write(
            &mut self,
            handle: BackendHandle,
            offset: u64,
            buffer: &[u8],
        ) -> Result<usize, BackendError> {
            let (path, access) = self
                .handles
                .get(&handle)
                .cloned()
                .ok_or(BackendError::InvalidHandle)?;
            if !access.can_write() {
                return Err(BackendError::PermissionDenied);
            }
            let start = usize::try_from(offset).map_err(|_| BackendError::InvalidInput)?;
            let end = start
                .checked_add(buffer.len())
                .ok_or(BackendError::InvalidInput)?;
            let file = self.files.get_mut(&path).ok_or(BackendError::NotFound)?;
            if end > file.len() {
                file.resize(end, 0);
            }
            file[start..end].copy_from_slice(buffer);
            Ok(buffer.len())
        }

        fn metadata(&mut self, path: &str) -> Result<RemoteMetadata, BackendError> {
            let file = self.files.get(path).ok_or(BackendError::NotFound)?;
            Ok(RemoteMetadata {
                kind: RemoteObjectKind::File,
                size: file.len() as u64,
                mode: 0o600,
            })
        }

        fn metadata_handle(
            &mut self,
            handle: BackendHandle,
        ) -> Result<RemoteMetadata, BackendError> {
            let path = self
                .handles
                .get(&handle)
                .map(|(path, _)| path.clone())
                .ok_or(BackendError::InvalidHandle)?;
            self.metadata(&path)
        }

        fn read_directory(
            &mut self,
            _path: &str,
        ) -> Result<Vec<RemoteDirectoryEntry>, BackendError> {
            Err(BackendError::NotDirectory)
        }

        fn remove_file(&mut self, path: &str) -> Result<(), BackendError> {
            self.files
                .remove(path)
                .map(|_| ())
                .ok_or(BackendError::NotFound)
        }

        fn create_directory(&mut self, _path: &str, _mode: u32) -> Result<(), BackendError> {
            Err(BackendError::Unsupported)
        }

        fn remove_directory(&mut self, _path: &str) -> Result<(), BackendError> {
            Err(BackendError::Unsupported)
        }

        fn rename(
            &mut self,
            from: &str,
            to: &str,
            replace_existing: bool,
        ) -> Result<(), BackendError> {
            if !replace_existing && self.files.contains_key(to) {
                return Err(BackendError::AlreadyExists);
            }
            let contents = self.files.remove(from).ok_or(BackendError::NotFound)?;
            if replace_existing {
                self.files.remove(to);
            }
            self.files.insert(to.to_owned(), contents);
            for (path, _) in self.handles.values_mut() {
                if path == from {
                    *path = to.to_owned();
                }
            }
            Ok(())
        }

        fn set_len(&mut self, handle: BackendHandle, len: u64) -> Result<(), BackendError> {
            let (path, access) = self
                .handles
                .get(&handle)
                .cloned()
                .ok_or(BackendError::InvalidHandle)?;
            if !access.can_write() {
                return Err(BackendError::PermissionDenied);
            }
            let len = usize::try_from(len).map_err(|_| BackendError::InvalidInput)?;
            self.files
                .get_mut(&path)
                .ok_or(BackendError::NotFound)?
                .resize(len, 0);
            Ok(())
        }

        fn sync(&mut self, handle: BackendHandle) -> Result<(), BackendError> {
            self.handles
                .contains_key(&handle)
                .then_some(())
                .ok_or(BackendError::InvalidHandle)
        }
    }

    #[test]
    fn backend_supports_offset_reads_and_writes() {
        let mut backend = FakeRemoteFileSystem::default();
        let handle = backend
            .open(
                "/remote/file",
                AccessMode::ReadWrite,
                OpenOptions {
                    create: true,
                    ..OpenOptions::default()
                },
            )
            .unwrap();

        assert_eq!(backend.write(handle, 2, b"x").unwrap(), 1);
        let mut buffer = [0xff; 3];
        assert_eq!(backend.read(handle, 0, &mut buffer).unwrap(), 3);
        assert_eq!(buffer, [0, 0, b'x']);
        assert_eq!(backend.metadata("/remote/file").unwrap().size, 3);
    }

    #[test]
    fn backend_enforces_open_access_and_handle_lifecycle() {
        let mut backend = FakeRemoteFileSystem::default();
        backend
            .files
            .insert("/remote/read-only".into(), b"data".to_vec());
        let handle = backend
            .open(
                "/remote/read-only",
                AccessMode::ReadOnly,
                OpenOptions::default(),
            )
            .unwrap();

        assert_eq!(
            backend.write(handle, 0, b"x"),
            Err(BackendError::PermissionDenied)
        );
        assert_eq!(backend.close(handle), Ok(()));
        assert_eq!(
            backend.read(handle, 0, &mut [0; 1]),
            Err(BackendError::InvalidHandle)
        );
    }

    #[test]
    fn backend_rejects_exclusive_create_for_existing_file() {
        let mut backend = FakeRemoteFileSystem::default();
        backend.files.insert("/remote/existing".into(), Vec::new());
        assert_eq!(
            backend.open(
                "/remote/existing",
                AccessMode::ReadWrite,
                OpenOptions {
                    create: true,
                    exclusive: true,
                    ..OpenOptions::default()
                }
            ),
            Err(BackendError::AlreadyExists)
        );
    }
}
