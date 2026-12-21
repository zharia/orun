//! Shared, strict configuration schema for the SFTP daemon and its profile manager.
//!
//! Keeping both binaries on this single type prevents the setup wizard from
//! emitting TOML that the long-running daemon interprets differently.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DaemonConfig {
    pub profiles: BTreeMap<String, ProfileConfig>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileConfig {
    pub host: String,
    #[serde(default = "default_port")]
    pub port: u16,
    pub username: String,
    pub password_file: String,
    /// Complete OpenSSH public-key line pinned to this remote host.
    pub host_key: String,
    pub remote_root: String,
    #[serde(default = "default_connect_timeout")]
    pub connect_timeout_secs: u64,
    #[serde(default = "default_request_timeout")]
    pub request_timeout_secs: u64,
}

fn default_port() -> u16 {
    22
}

fn default_connect_timeout() -> u64 {
    10
}

fn default_request_timeout() -> u64 {
    15
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_schema_round_trips_daemon_profile_defaults() {
        let source = r#"
            [profiles.archive]
            host = "sftp.example.test"
            username = "operator"
            password_file = "/etc/orun/secrets/archive.password"
            host_key = "ssh-ed25519 AAAA"
            remote_root = "/exports"
        "#;
        let config: DaemonConfig = toml::from_str(source).unwrap();
        let profile = config.profiles.get("archive").unwrap();
        assert_eq!(profile.port, 22);
        assert_eq!(profile.connect_timeout_secs, 10);
        assert_eq!(profile.request_timeout_secs, 15);
        let encoded = toml::to_string_pretty(&config).unwrap();
        let _: DaemonConfig = toml::from_str(&encoded).unwrap();
    }

    #[test]
    fn shared_schema_rejects_unknown_profile_fields() {
        let source = r#"
            [profiles.archive]
            host = "sftp.example.test"
            username = "operator"
            password_file = "/etc/orun/secrets/archive.password"
            host_key = "ssh-ed25519 AAAA"
            remote_root = "/exports"
            insecure_skip_host_key_check = true
        "#;
        assert!(toml::from_str::<DaemonConfig>(source).is_err());
    }
}
