use std::{
    collections::BTreeMap,
    env,
    error::Error,
    fs,
    fs::OpenOptions,
    io::{Read, Write},
    process::ExitCode,
    time::Duration,
};
use std::os::fd::AsRawFd;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt};

use orun_sftp_core::{ProfileMount, ProfileName, RemoteRoot};
use orun_sftp_redox::{SftpScheme, serve};
use orun_sftp_libssh2::{ConnectionConfig, Libssh2Backend};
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
    password_file: String,
    /// OpenSSH public-key line pinned to this profile's remote host.
    host_key: String,
    remote_root: String,
    #[serde(default = "default_connect_timeout")]
    connect_timeout_secs: u64,
    #[serde(default = "default_request_timeout")]
    request_timeout_secs: u64,
}

fn read_password_file(path: &str) -> Result<String, Box<dyn Error>> {
    // Open the inode once, refuse symlinks atomically, and inspect/read that
    // same descriptor. A symlink_metadata()+read(path) sequence is vulnerable
    // to replacement between the check and the subsequent path-based read.
    let mut options = OpenOptions::new();
    options.read(true).custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC);
    let file = options.open(path)?;
    let metadata = file.metadata()?;
    if !metadata.file_type().is_file() {
        return Err(format!("password secret is not a regular file: {path}").into());
    }
    // Bind the secret to the daemon identity as well as its mode. A private
    // file owned by another account is not an acceptable daemon credential.
    let effective_uid = unsafe { libc::geteuid() };
    if metadata.uid() != effective_uid {
        return Err(format!(
            "password file must be owned by the daemon effective UID ({effective_uid}): {path}"
        ).into());
    }
    if metadata.permissions().mode() & 0o7777 & !0o600 != 0 {
        return Err(format!("password file must be private to its owner (mode 0600 or stricter): {path}").into());
    }
    let mut bytes = Vec::with_capacity(256);
    file.take(4097).read_to_end(&mut bytes)?;
    if bytes.is_empty() || bytes.len() > 4096 {
        return Err(format!("password file is empty or exceeds 4096 bytes: {path}").into());
    }
    let mut password = String::from_utf8(bytes)?;
    while password.ends_with('\n') || password.ends_with('\r') {
        password.pop();
    }
    if password.is_empty() {
        return Err(format!("password file contains no password: {path}").into());
    }
    Ok(password)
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

fn redirect_stderr_to_log() -> std::io::Result<()> {
    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .open("/home/root/orun-sftp-daemon.log")?;
    if unsafe { libc::dup2(file.as_raw_fd(), 2) } < 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

fn diagnostic(message: &str) {
    eprintln!("{message}");
    // Redox Ion detaches background process console streams. Keep a fixed,
    // unconditionally available guest-side log so startup failures remain
    // observable even when environment export is unavailable in the shell.
    let result = OpenOptions::new()
        .create(true)
        .append(true)
        .open("/home/root/orun-sftp-daemon.log")
        .and_then(|mut file| writeln!(file, "{message}"));
    if let Err(error) = result {
        eprintln!("orun-sftp-daemon: could not append diagnostic log: {error}");
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    diagnostic("orun-sftp-daemon: process started");
    if env::var_os("ORUN_SFTP_DEBUG").is_some() {
        if let Err(error) = redirect_stderr_to_log() {
            diagnostic(&format!(
                "orun-sftp-daemon: stderr redirection failed: {error}"
            ));
        } else {
            diagnostic("orun-sftp-daemon: stderr redirected for libssh2 diagnostics");
        }
    }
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
        if profile.host.is_empty() || profile.username.is_empty() || profile.password_file.is_empty()
        {
            return Err(format!("profile {profile_name} has an empty required field").into());
        }
        if profile.port == 0 || profile.connect_timeout_secs == 0 || profile.request_timeout_secs == 0
        {
            return Err(format!("profile {profile_name} has an invalid port or timeout").into());
        }

        let password = read_password_file(&profile.password_file).map_err(|error| {
            format!("profile {profile_name} password secret is unavailable or unsafe: {error}")
        })?;
        let name = ProfileName::parse(&profile_name)
            .map_err(|error| format!("invalid profile name {profile_name}: {error:?}"))?;
        let remote_root = RemoteRoot::parse(&profile.remote_root)
            .map_err(|error| format!("invalid remote root for {profile_name}: {error:?}"))?;

        diagnostic(&format!("connecting outbound SFTP profile: {profile_name}"));
        let backend = Libssh2Backend::connect_with_diagnostic(ConnectionConfig {
            host: profile.host,
            port: profile.port,
            username: profile.username,
            password,
            host_key_openssh: profile.host_key,
            remote_root: profile.remote_root,
            connect_timeout: Duration::from_secs(profile.connect_timeout_secs),
            request_timeout: Duration::from_secs(profile.request_timeout_secs),
        }, diagnostic)
        .map_err(|error| format!("could not connect SFTP profile {profile_name}: {error:?}"))?;
        diagnostic(&format!("connected outbound SFTP profile: {profile_name}"));

        scheme
            .add_profile(ProfileMount { name, remote_root }, backend)
            .map_err(|error| format!("could not register profile {profile_name}: {error:?}"))?;
        diagnostic(&format!("registered outbound SFTP profile: {profile_name}"));
    }

    diagnostic("starting Redox sftp scheme service");
    serve(scheme).map_err(|error| format!("SFTP scheme service failed: {error:?}"))?;
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            diagnostic(&format!("orun-sftp-daemon: {error}"));
            ExitCode::FAILURE
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_path(label: &str) -> std::path::PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock")
            .as_nanos();
        env::temp_dir().join(format!("orun-sftp-{label}-{}-{nonce}", std::process::id()))
    }

    #[test]
    fn reads_owner_private_password_file_and_trims_line_ending() {
        let path = unique_path("secret");
        fs::write(&path, b"correct horse battery staple\n").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();

        assert_eq!(
            read_password_file(path.to_str().unwrap()).unwrap(),
            "correct horse battery staple"
        );
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn rejects_group_or_other_readable_password_file() {
        let path = unique_path("permissive");
        fs::write(&path, b"secret").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();

        assert!(read_password_file(path.to_str().unwrap()).is_err());
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn rejects_symlink_password_file() {
        use std::os::unix::fs::symlink;

        let target = unique_path("target");
        let link = unique_path("link");
        fs::write(&target, b"secret").unwrap();
        fs::set_permissions(&target, fs::Permissions::from_mode(0o600)).unwrap();
        symlink(&target, &link).unwrap();

        assert!(read_password_file(link.to_str().unwrap()).is_err());
        fs::remove_file(link).unwrap();
        fs::remove_file(target).unwrap();
    }

    #[test]
    fn rejects_empty_password_file() {
        let path = unique_path("empty");
        fs::write(&path, b"").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();

        assert!(read_password_file(path.to_str().unwrap()).is_err());
        fs::remove_file(path).unwrap();
    }
}
