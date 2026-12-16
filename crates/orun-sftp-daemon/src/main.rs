use std::{
    collections::BTreeMap,
    env,
    error::Error,
    fs,
    process::ExitCode,
    time::Duration,
};

use orun_sftp_core::{ProfileMount, ProfileName, RemoteRoot};
use orun_sftp_redox::{SftpScheme, serve};
use orun_sftp_russh::{ConnectionConfig, RusshBackend};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DaemonConfig {
    profiles: BTreeMap<String, ProfileConfig>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ProfileConfig {
    host: String,
    #[serde(default = "default_port")]
    port: u16,
    username: String,
    password_env: String,
    /// OpenSSH public-key line pinned to this profile's remote host.
    host_key: String,
    remote_root: String,
    #[serde(default = "default_connect_timeout")]
    connect_timeout_secs: u64,
    #[serde(default = "default_request_timeout")]
    request_timeout_secs: u64,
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

fn run() -> Result<(), Box<dyn Error>> {
    let config_path = env::args()
        .nth(1)
        .unwrap_or_else(|| "/etc/orun/sftp.toml".to_owned());
    let source = fs::read_to_string(&config_path)?;
    let config: DaemonConfig = toml::from_str(&source)?;
    if config.profiles.is_empty() {
        return Err("configuration contains no SFTP profiles".into());
    }

    let mut scheme = SftpScheme::new();
    for (profile_name, profile) in config.profiles {
        if profile.host.is_empty() || profile.username.is_empty() || profile.password_env.is_empty()
        {
            return Err(format!("profile {profile_name} has an empty required field").into());
        }
        if profile.port == 0 || profile.connect_timeout_secs == 0 || profile.request_timeout_secs == 0
        {
            return Err(format!("profile {profile_name} has an invalid port or timeout").into());
        }

        let password = env::var(&profile.password_env).map_err(|_| {
            format!(
                "profile {profile_name} requires environment variable {}",
                profile.password_env
            )
        })?;
        let name = ProfileName::parse(&profile_name)
            .map_err(|error| format!("invalid profile name {profile_name}: {error:?}"))?;
        let remote_root = RemoteRoot::parse(&profile.remote_root)
            .map_err(|error| format!("invalid remote root for {profile_name}: {error:?}"))?;

        let backend = RusshBackend::connect(ConnectionConfig {
            host: profile.host,
            port: profile.port,
            username: profile.username,
            password,
            host_key_openssh: profile.host_key,
            remote_root: profile.remote_root,
            connect_timeout: Duration::from_secs(profile.connect_timeout_secs),
            request_timeout: Duration::from_secs(profile.request_timeout_secs),
        })
        .map_err(|error| format!("could not connect SFTP profile {profile_name}: {error:?}"))?;

        scheme
            .add_profile(ProfileMount { name, remote_root }, backend)
            .map_err(|error| format!("could not register profile {profile_name}: {error:?}"))?;
        eprintln!("registered outbound SFTP profile: {profile_name}");
    }

    serve(scheme).map_err(|error| format!("SFTP scheme service failed: {error:?}"))?;
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("orun-sftp-daemon: {error}");
            ExitCode::FAILURE
        }
    }
}
