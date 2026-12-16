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

        let components: Vec<&str> = path.split('/').filter(|part| !part.is_empty()).collect();
        if components.is_empty() {
            return Ok(Self {
                profile: None,
                remote_path: RemotePath::default(),
            });
        }

        let profile = ProfileName::parse(components[0])?;
        let mut remote_components = Vec::with_capacity(components.len().saturating_sub(1));
        for component in components.iter().skip(1) {
            if *component == "." || *component == ".." {
                return Err(PathError::PathTraversal);
            }
            remote_components.push((*component).to_owned());
        }

        Ok(Self {
            profile: Some(profile),
            remote_path: RemotePath::from_components(remote_components),
        })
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
    fn rejects_dot_and_dotdot_components() {
        assert_eq!(
            SchemePath::parse("profile/../etc/passwd"),
            Err(PathError::PathTraversal)
        );
        assert_eq!(
            SchemePath::parse("profile/./file"),
            Err(PathError::PathTraversal)
        );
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
