use std::{
    env,
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    net::ToSocketAddrs,
    os::fd::AsRawFd,
    os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt},
    os::unix::process::CommandExt,
    path::{Path, PathBuf},
    time::Duration,
};

use orun_sftp_core::{ProfileName, RemoteFileSystem, RemoteObjectKind};
use orun_sftp_daemon::{DaemonConfig as Config, ProfileConfig as Profile};
use orun_sftp_libssh2::{ConnectionConfig, Libssh2Backend, scan_host_key};

const CONFIG_PATH: &str = "/etc/orun/sftp.toml";
const SECRET_DIR: &str = "/etc/orun/secrets";
const CONNECT_TIMEOUT_SECS: u64 = 10;
const REQUEST_TIMEOUT_SECS: u64 = 15;

struct EchoGuard {
    fd: i32,
    original: libc::termios,
}

impl EchoGuard {
    fn disable(fd: i32) -> io::Result<Self> {
        let mut original = std::mem::MaybeUninit::<libc::termios>::uninit();
        if unsafe { libc::tcgetattr(fd, original.as_mut_ptr()) } != 0 {
            return Err(io::Error::last_os_error());
        }
        let original = unsafe { original.assume_init() };
        let mut hidden = original;
        hidden.c_lflag &= !(libc::ECHO | libc::ECHONL);
        if unsafe { libc::tcsetattr(fd, libc::TCSAFLUSH, &hidden) } != 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(Self { fd, original })
    }
}

impl Drop for EchoGuard {
    fn drop(&mut self) {
        unsafe {
            libc::tcsetattr(self.fd, libc::TCSAFLUSH, &self.original);
        }
    }
}

fn prompt(label: &str, default: Option<&str>) -> io::Result<String> {
    match default {
        Some(value) => print!("{label} [{value}]: "),
        None => print!("{label}: "),
    }
    io::stdout().flush()?;
    let mut value = String::new();
    io::stdin().read_line(&mut value)?;
    let value = value.trim().to_owned();
    if value.is_empty() {
        Ok(default.unwrap_or_default().to_owned())
    } else {
        Ok(value)
    }
}

fn prompt_secret(label: &str) -> Result<String, Box<dyn std::error::Error>> {
    let fd = io::stdin().as_raw_fd();
    let _echo = EchoGuard::disable(fd)
        .map_err(|error| format!("secure hidden password input is unavailable: {error}"))?;
    eprint!("{label}: ");
    io::stderr().flush()?;
    let mut value = String::new();
    io::stdin().read_line(&mut value)?;
    eprintln!();
    let value = value
        .trim_end_matches(|character| character == '\r' || character == '\n')
        .to_owned();
    if value.is_empty() || value.len() > 4096 {
        return Err("password must contain between 1 and 4096 bytes".into());
    }
    Ok(value)
}

fn read_config(path: &Path) -> Result<Config, Box<dyn std::error::Error>> {
    match fs::symlink_metadata(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Config::default()),
        Err(error) => return Err(error.into()),
        Ok(metadata) if !metadata.file_type().is_file() => {
            return Err("SFTP configuration must be a regular, non-symlink file".into());
        }
        Ok(_) => {}
    }
    let mut options = OpenOptions::new();
    options
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC);
    let mut file = options.open(path)?;
    let mut source = String::new();
    file.read_to_string(&mut source)?;
    let config: Config = toml::from_str(&source)?;
    validate_config(&config)?;
    Ok(config)
}

fn validate_config(config: &Config) -> Result<(), Box<dyn std::error::Error>> {
    for (name, profile) in &config.profiles {
        ProfileName::parse(name)
            .map_err(|error| format!("invalid profile name {name}: {error:?}"))?;
        if profile.host.trim().is_empty()
            || profile.username.trim().is_empty()
            || profile.password_file.trim().is_empty()
            || profile.host_key.trim().is_empty()
            || !profile.remote_root.starts_with('/')
            || profile.port == 0
            || profile.connect_timeout_secs == 0
            || profile.request_timeout_secs == 0
        {
            return Err(format!("profile '{name}' has invalid or empty required fields").into());
        }
    }
    Ok(())
}

fn atomic_write(path: &Path, bytes: &[u8], mode: u32) -> Result<(), Box<dyn std::error::Error>> {
    let parent = path.parent().ok_or("target path has no parent directory")?;
    fs::create_dir_all(parent)?;
    let temporary = parent.join(format!(
        ".{}.{}.tmp",
        path.file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("orun-sftp"),
        std::process::id()
    ));
    let mut options = OpenOptions::new();
    options
        .write(true)
        .create_new(true)
        .mode(mode)
        .custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC);
    let mut file = options.open(&temporary)?;
    let result = (|| -> Result<(), Box<dyn std::error::Error>> {
        file.write_all(bytes)?;
        file.sync_all()?;
        fs::rename(&temporary, path)?;
        if let Ok(directory) = File::open(parent) {
            let _ = directory.sync_all();
        }
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

fn ensure_private_directory(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => {
            if !metadata.file_type().is_dir() || metadata.uid() != unsafe { libc::geteuid() } {
                return Err(
                    "credential directory must be a real directory owned by this user".into(),
                );
            }
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => fs::create_dir_all(path)?,
        Err(error) => return Err(error.into()),
    }
    fs::set_permissions(path, fs::Permissions::from_mode(0o700))?;
    Ok(())
}

fn save_profile(
    config_path: &Path,
    config: &Config,
    profile_name: &str,
    password: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    // Validate the exact generated bytes against the daemon's strict schema
    // before creating any credential material.
    let serialized = toml::to_string_pretty(config)?;
    let parsed: Config = toml::from_str(&serialized)?;
    validate_config(&parsed)?;
    let secret_dir = Path::new(SECRET_DIR);
    ensure_private_directory(secret_dir)?;
    let secret_path = secret_dir.join(format!("{profile_name}.password"));
    if fs::symlink_metadata(&secret_path).is_ok() {
        return Err("credential path already exists; refusing to overwrite it".into());
    }
    atomic_write(&secret_path, password.as_bytes(), 0o600)?;
    if let Err(error) = atomic_write(config_path, serialized.as_bytes(), 0o600) {
        let _ = fs::remove_file(secret_path);
        return Err(error);
    }
    Ok(())
}

fn read_password(path: &str) -> Result<String, Box<dyn std::error::Error>> {
    let mut options = OpenOptions::new();
    options
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC);
    let mut file = options.open(path)?;
    let metadata = file.metadata()?;
    if !metadata.file_type().is_file()
        || metadata.uid() != unsafe { libc::geteuid() }
        || metadata.permissions().mode() & 0o7777 & !0o600 != 0
    {
        return Err("credential file is not a private regular file owned by this user".into());
    }
    let mut bytes = Vec::new();
    file.take(4097).read_to_end(&mut bytes)?;
    if bytes.is_empty() || bytes.len() > 4096 {
        return Err("credential file is empty or exceeds 4096 bytes".into());
    }
    let mut password = String::from_utf8(bytes)?;
    while password.ends_with('\n') || password.ends_with('\r') {
        password.pop();
    }
    if password.is_empty() {
        return Err("credential file contains no password".into());
    }
    Ok(password)
}

fn test_profile(profile: &Profile) -> Result<(), Box<dyn std::error::Error>> {
    let password = read_password(&profile.password_file)?;
    let mut backend = Libssh2Backend::connect(ConnectionConfig {
        host: profile.host.clone(),
        port: profile.port,
        username: profile.username.clone(),
        password,
        host_key_openssh: profile.host_key.clone(),
        remote_root: profile.remote_root.clone(),
        connect_timeout: Duration::from_secs(profile.connect_timeout_secs),
        request_timeout: Duration::from_secs(profile.request_timeout_secs),
    })
    .map_err(|error| format!("connection test failed: {error:?}"))?;
    let root_metadata = backend
        .metadata_follow(&profile.remote_root)
        .map_err(|error| format!("remote root validation failed: {error:?}"))?;
    if root_metadata.kind != RemoteObjectKind::Directory {
        return Err("configured remote root exists but is not a directory".into());
    }
    backend
        .read_directory(&profile.remote_root)
        .map_err(|error| format!("remote root listing failed: {error:?}"))?;
    Ok(())
}

fn setup(config_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    println!("Orun SFTP connection setup");
    println!("This creates an outbound SFTP connection exposed at /scheme/sftp/<profile>/.");
    let mut config = read_config(config_path)?;

    let name = prompt("Profile name", None)?;
    let name =
        ProfileName::parse(&name).map_err(|error| format!("invalid profile name: {error:?}"))?;
    if config.profiles.contains_key(name.as_str()) {
        return Err(format!(
            "profile '{}' already exists; no files were changed",
            name.as_str()
        )
        .into());
    }

    let host = prompt("SFTP server hostname or IP address", None)?;
    if host.is_empty() {
        return Err("server hostname is required".into());
    }
    let port_text = prompt("SSH port", Some("22"))?;
    let port: u16 = port_text
        .parse()
        .map_err(|_| "port must be between 1 and 65535")?;
    if port == 0 {
        return Err("port must be between 1 and 65535".into());
    }
    (host.as_str(), port)
        .to_socket_addrs()
        .map_err(|error| format!("could not resolve {host}: {error}"))?
        .next()
        .ok_or("hostname resolved to no addresses")?;

    println!("Discovering the SSH host key from {host}:{port}...");
    let discovered = scan_host_key(&host, port, Duration::from_secs(CONNECT_TIMEOUT_SECS))
        .map_err(|error| format!("SSH host-key discovery failed: {error:?}"))?;
    println!("Server key algorithm: {}", discovered.algorithm);
    println!("Server fingerprint: {}", discovered.sha256_fingerprint);
    println!("This fingerprint was retrieved from the server you contacted.");
    println!(
        "It is not independently authenticated unless compared with a value supplied through a trusted channel."
    );

    let expected = prompt(
        "Expected SHA-256 fingerprint (leave blank if unavailable)",
        Some(""),
    )?;
    if !expected.is_empty() && expected != discovered.sha256_fingerprint {
        return Err(
            "fingerprint mismatch; connection was not trusted and nothing was saved".into(),
        );
    }
    if expected.is_empty() {
        let approval = prompt(
            "Trust this key for this profile? Type TRUST to continue",
            None,
        )?;
        if approval != "TRUST" {
            return Err("host key was not trusted; nothing was saved".into());
        }
    } else {
        println!("Independent fingerprint matched.");
    }

    let username = prompt("Remote username", None)?;
    if username.is_empty() {
        return Err("remote username is required".into());
    }
    let remote_root = prompt("Remote directory to expose", Some("/"))?;
    if !remote_root.starts_with('/') {
        return Err("remote root must be an absolute path".into());
    }

    let password = prompt_secret("Remote account password")?;
    let confirmation = prompt_secret("Confirm password")?;
    if password != confirmation {
        return Err("passwords do not match; nothing was saved".into());
    }

    let secret_path = Path::new(SECRET_DIR).join(format!("{}.password", name.as_str()));
    let candidate = Profile {
        host: host.clone(),
        port,
        username,
        password_file: secret_path.to_string_lossy().into_owned(),
        host_key: discovered.openssh_line,
        remote_root,
        connect_timeout_secs: CONNECT_TIMEOUT_SECS,
        request_timeout_secs: REQUEST_TIMEOUT_SECS,
    };
    println!("Testing authentication, host-key pin and remote directory...");
    let mut password_probe = Libssh2Backend::connect(ConnectionConfig {
        host: candidate.host.clone(),
        port: candidate.port,
        username: candidate.username.clone(),
        password: password.clone(),
        host_key_openssh: candidate.host_key.clone(),
        remote_root: candidate.remote_root.clone(),
        connect_timeout: Duration::from_secs(candidate.connect_timeout_secs),
        request_timeout: Duration::from_secs(candidate.request_timeout_secs),
    })
    .map_err(|error| format!("connection test failed ({error:?}); profile was not saved"))?;
    let root_metadata = password_probe
        .metadata_follow(&candidate.remote_root)
        .map_err(|error| {
            format!("remote root validation failed ({error:?}); profile was not saved")
        })?;
    if root_metadata.kind != RemoteObjectKind::Directory {
        return Err("configured remote root is not a directory; profile was not saved".into());
    }
    password_probe
        .read_directory(&candidate.remote_root)
        .map_err(|error| {
            format!("remote root listing failed ({error:?}); profile was not saved")
        })?;
    drop(password_probe);

    config.profiles.insert(name.as_str().to_owned(), candidate);
    save_profile(config_path, &config, name.as_str(), &password)?;
    println!("Connection saved and tested successfully.");
    println!("Local path: /scheme/sftp/{}/", name.as_str());
    let start_now = prompt("Start the SFTP scheme service now? (y/N)", Some("N"))?;
    if matches!(start_now.to_ascii_lowercase().as_str(), "y" | "yes") {
        start_service(config_path)?;
    } else {
        println!("Profile saved. Start it later with: orun-sftp start");
    }
    Ok(())
}

fn list(config_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let config = read_config(config_path)?;
    if config.profiles.is_empty() {
        println!("No SFTP profiles configured. Run 'orun-sftp setup' to add one.");
        return Ok(());
    }
    for (name, profile) in config.profiles {
        println!(
            "{name}: {}@{}:{} -> {} (scheme: /scheme/sftp/{name}/)",
            profile.username, profile.host, profile.port, profile.remote_root
        );
    }
    Ok(())
}

fn test(config_path: &Path, name: &str) -> Result<(), Box<dyn std::error::Error>> {
    let config = read_config(config_path)?;
    let profile = config.profiles.get(name).ok_or("profile not found")?;
    println!("Testing SFTP profile '{name}'...");
    test_profile(profile)?;
    println!(
        "Connection, host-key verification, authentication and remote-root validation passed."
    );
    Ok(())
}

fn remove_profile(config_path: &Path, name: &str) -> Result<(), Box<dyn std::error::Error>> {
    ProfileName::parse(name).map_err(|error| format!("invalid profile name: {error:?}"))?;
    let mut config = read_config(config_path)?;
    let profile = config.profiles.get(name).ok_or("profile not found")?;
    let expected_secret = Path::new(SECRET_DIR).join(format!("{name}.password"));
    let secret_path = PathBuf::from(&profile.password_file);
    if secret_path != expected_secret {
        return Err(
            "profile uses an externally managed credential path; refusing to delete it".into(),
        );
    }
    let confirmation = prompt(
        &format!("Type REMOVE to delete profile '{name}' and its saved password"),
        None,
    )?;
    if confirmation != "REMOVE" {
        return Err("profile removal cancelled".into());
    }

    config.profiles.remove(name);
    let serialized = toml::to_string_pretty(&config)?;
    let parsed: Config = toml::from_str(&serialized)?;
    validate_config(&parsed)?;
    let tombstone = Path::new(SECRET_DIR).join(format!(".{name}.{}.removing", std::process::id()));
    if fs::symlink_metadata(&tombstone).is_ok() {
        return Err(
            "a previous profile-removal recovery file exists; inspect it before retrying".into(),
        );
    }
    let secret_exists = match fs::symlink_metadata(&secret_path) {
        Ok(metadata) => {
            if !metadata.file_type().is_file()
                || metadata.uid() != unsafe { libc::geteuid() }
                || metadata.permissions().mode() & 0o7777 & !0o600 != 0
            {
                return Err(
                    "saved credential is not a private regular file owned by this user".into(),
                );
            }
            fs::rename(&secret_path, &tombstone)?;
            true
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => false,
        Err(error) => return Err(error.into()),
    };

    if let Err(error) = atomic_write(config_path, serialized.as_bytes(), 0o600) {
        if secret_exists {
            let _ = fs::rename(&tombstone, &secret_path);
        }
        return Err(error);
    }
    if secret_exists {
        fs::remove_file(&tombstone)?;
    }
    println!("Profile '{name}' removed. Restart the SFTP daemon for the change to take effect.");
    Ok(())
}

fn status() {
    if fs::metadata("/scheme/sftp").is_ok() {
        println!("SFTP scheme: registered");
    } else {
        println!("SFTP scheme: not registered");
    }
}

fn show_logs() -> Result<(), Box<dyn std::error::Error>> {
    let path = Path::new("/home/root/orun-sftp-daemon.log");
    let contents = match fs::read_to_string(path) {
        Ok(contents) => contents,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            println!("No SFTP daemon log exists yet.");
            return Ok(());
        }
        Err(error) => return Err(error.into()),
    };
    let mut lines: Vec<_> = contents.lines().rev().take(40).collect();
    lines.reverse();
    for line in lines {
        println!("{line}");
    }
    Ok(())
}

fn start_service(config_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    if fs::metadata("/scheme/sftp").is_ok() {
        return Err(
            "the SFTP scheme is already registered; refusing to start a duplicate daemon".into(),
        );
    }
    let config = read_config(config_path)?;
    if config.profiles.is_empty() {
        return Err("no SFTP profiles are configured; run 'orun-sftp setup' first".into());
    }
    println!("Starting the SFTP scheme service in the foreground.");
    println!("Press Ctrl-C to stop it. Diagnostics: /home/root/orun-sftp-daemon.log");
    let error = std::process::Command::new("/usr/bin/orun-sftp-daemon")
        .arg(config_path)
        .exec();
    Err(format!("could not execute SFTP daemon: {error}").into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temporary_directory() -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock")
            .as_nanos();
        let path =
            env::temp_dir().join(format!("orun-sftp-manager-{}-{nonce}", std::process::id()));
        fs::create_dir_all(&path).expect("create test directory");
        path
    }

    #[test]
    fn generated_profile_config_round_trips_through_daemon_schema() {
        let mut config = Config::default();
        config.profiles.insert(
            "archive".to_owned(),
            Profile {
                host: "sftp.example.test".to_owned(),
                port: 22,
                username: "operator".to_owned(),
                password_file: "/etc/orun/secrets/archive.password".to_owned(),
                host_key: "ssh-ed25519 AAAA".to_owned(),
                remote_root: "/exports".to_owned(),
                connect_timeout_secs: CONNECT_TIMEOUT_SECS,
                request_timeout_secs: REQUEST_TIMEOUT_SECS,
            },
        );
        let encoded = toml::to_string_pretty(&config).expect("serialize generated config");
        let decoded: Config = toml::from_str(&encoded).expect("parse generated config");
        let profile = decoded.profiles.get("archive").expect("profile retained");
        assert_eq!(profile.host, "sftp.example.test");
        assert_eq!(profile.remote_root, "/exports");
        assert_eq!(profile.host_key, "ssh-ed25519 AAAA");
    }

    #[test]
    fn atomic_write_creates_owner_only_file() {
        let directory = temporary_directory();
        let target = directory.join("profile.toml");
        atomic_write(&target, b"profiles = {}", 0o600).expect("atomic write");
        let metadata = fs::metadata(&target).expect("stat written file");
        assert_eq!(metadata.permissions().mode() & 0o777, 0o600);
        assert_eq!(fs::read(&target).unwrap(), b"profiles = {}");
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn configuration_reader_rejects_symlinks() {
        use std::os::unix::fs::symlink;

        let directory = temporary_directory();
        let target = directory.join("real.toml");
        let link = directory.join("linked.toml");
        fs::write(&target, "profiles = {}").unwrap();
        symlink(&target, &link).unwrap();
        assert!(read_config(&link).is_err());
        fs::remove_dir_all(directory).unwrap();
    }
}

fn main() {
    let mut args = env::args().skip(1);
    let command = args.next().unwrap_or_else(|| "help".to_owned());
    let config_path =
        PathBuf::from(env::var("ORUN_SFTP_CONFIG").unwrap_or_else(|_| CONFIG_PATH.to_owned()));
    let result = match command.as_str() {
        "setup" => setup(&config_path),
        "list" => list(&config_path),
        "test" => match args.next() {
            Some(name) => test(&config_path, &name),
            None => Err("usage: orun-sftp test <profile>".into()),
        },
        "start" => start_service(&config_path),
        "status" => {
            status();
            Ok(())
        }
        "logs" => show_logs(),
        "remove" => match args.next() {
            Some(name) => remove_profile(&config_path, &name),
            None => Err("usage: orun-sftp remove <profile>".into()),
        },
        "help" | "--help" | "-h" => {
            println!("Orun SFTP profile manager");
            println!("  orun-sftp setup          Guided connection setup");
            println!("  orun-sftp list           List configured profiles");
            println!("  orun-sftp test <profile> Test a saved connection");
            println!("  orun-sftp start          Start the SFTP scheme service (foreground)");
            println!("  orun-sftp status         Show whether the SFTP scheme is registered");
            println!("  orun-sftp logs           Show the last 40 daemon log lines");
            println!("  orun-sftp remove <name>  Remove a profile and its saved password");
            println!("  orun-sftp help           Show this help");
            Ok(())
        }
        _ => Err("unknown command; run 'orun-sftp help'".into()),
    };
    if let Err(error) = result {
        eprintln!("orun-sftp: {error}");
        std::process::exit(1);
    }
}
