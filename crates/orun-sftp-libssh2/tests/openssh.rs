use orun_sftp_core::{AccessMode, BackendError, OpenOptions, RemoteFileSystem, RemoteObjectKind};
use orun_sftp_libssh2::{ConnectionConfig, Libssh2Backend, scan_host_key};
use std::{env, time::Duration};
fn test_config() -> ConnectionConfig {
    ConnectionConfig {
        host: env::var("ORUN_SFTP_TEST_HOST").expect("SFTP test host"),
        port: env::var("ORUN_SFTP_TEST_PORT")
            .expect("SFTP test port")
            .parse()
            .expect("valid SFTP test port"),
        username: env::var("ORUN_SFTP_TEST_USERNAME").expect("SFTP test username"),
        password: env::var("ORUN_SFTP_TEST_PASSWORD").expect("SFTP test password"),
        host_key_openssh: env::var("ORUN_SFTP_TEST_HOST_KEY").expect("pinned SFTP host key"),
        remote_root: "/home/runner".to_owned(),
        connect_timeout: Duration::from_secs(5),
        request_timeout: Duration::from_secs(5),
    }
}
#[test]
#[ignore = "requires the dedicated live OpenSSH acceptance harness"]
fn discovers_openssh_host_key_and_sha256_fingerprint_without_authentication() {
    let host = env::var("ORUN_SFTP_TEST_HOST").expect("SFTP test host");
    let port = env::var("ORUN_SFTP_TEST_PORT")
        .expect("SFTP test port")
        .parse()
        .expect("valid SFTP test port");
    let expected = env::var("ORUN_SFTP_TEST_HOST_KEY").expect("pinned SFTP host key");
    let discovered = scan_host_key(&host, port, Duration::from_secs(5))
        .expect("discover SSH host key without user authentication");
    assert_eq!(discovered.algorithm, "ssh-ed25519");
    assert!(discovered.sha256_fingerprint.starts_with("SHA256:"));
    assert!(!discovered.sha256_fingerprint.ends_with('='));
    let discovered_fields: Vec<_> = discovered.openssh_line.split_whitespace().collect();
    let expected_fields: Vec<_> = expected.split_whitespace().collect();
    assert_eq!(&discovered_fields[..2], &expected_fields[..2]);
}

#[test]
#[ignore = "requires the dedicated live OpenSSH acceptance harness"]
fn openssh_sftp_file_and_directory_round_trip() {
    let config = test_config();
    let mut backend = Libssh2Backend::connect(config).expect("connect to pinned OpenSSH server");
    let path = "/home/runner/ws10-round-trip.txt";
    let renamed = "/home/runner/ws10-renamed.txt";
    let handle = backend
        .open(
            path,
            AccessMode::ReadWrite,
            OpenOptions {
                create: true,
                exclusive: true,
                truncate: false,
                append: false,
                mode: 0o640,
            },
        )
        .expect("create remote file exclusively");
    assert_eq!(backend.write(handle, 0, b"alpha"), Ok(5));
    let mut contents = [0u8; 8];
    assert_eq!(backend.read(handle, 0, &mut contents), Ok(5));
    assert_eq!(&contents[..5], b"alpha");
    assert_eq!(backend.read(handle, 5, &mut contents), Ok(0));
    let created_metadata = backend.metadata_handle(handle).unwrap();
    assert_eq!(created_metadata.size, 5);
    assert_eq!(
        created_metadata.mode & 0o777,
        0o640,
        "remote file creation mode must be preserved"
    );
    backend
        .set_len(handle, 3)
        .expect("truncate through FSETSTAT");
    assert_eq!(backend.metadata_handle(handle).unwrap().size, 3);
    match backend.sync(handle) {
        Ok(()) | Err(BackendError::Unsupported) => {}
        Err(error) => panic!("unexpected fsync result: {error:?}"),
    }
    backend.close(handle).expect("close remote handle");
    let collision = "/home/runner/ws10-collision.txt";
    let existing = backend
        .open(
            collision,
            AccessMode::WriteOnly,
            OpenOptions {
                create: true,
                exclusive: true,
                mode: 0o600,
                ..OpenOptions::default()
            },
        )
        .expect("create existing rename destination");
    assert_eq!(backend.write(existing, 0, b"keep"), Ok(4));
    backend
        .close(existing)
        .expect("close existing rename destination");
    assert!(
        matches!(
            backend.rename(path, collision, false),
            Err(BackendError::AlreadyExists)
        ),
        "rename must preserve an existing destination"
    );
    assert_eq!(backend.metadata(collision).unwrap().size, 4);
    backend
        .remove_file(collision)
        .expect("remove rename collision fixture");
    let replace_target = backend
        .open(
            renamed,
            AccessMode::WriteOnly,
            OpenOptions {
                create: true,
                exclusive: true,
                mode: 0o600,
                ..OpenOptions::default()
            },
        )
        .expect("create replaceable rename destination");
    assert_eq!(backend.write(replace_target, 0, b"old"), Ok(3));
    backend
        .close(replace_target)
        .expect("close replaceable destination");
    backend
        .rename(path, renamed, true)
        .expect("rename with destination replacement");
    assert_eq!(backend.metadata(renamed).unwrap().size, 3);
    let replaced = backend
        .open(renamed, AccessMode::ReadOnly, OpenOptions::default())
        .expect("open replaced rename destination");
    let mut replaced_contents = [0u8; 4];
    assert_eq!(backend.read(replaced, 0, &mut replaced_contents), Ok(3));
    assert_eq!(&replaced_contents[..3], b"alp");
    backend.close(replaced).expect("close replaced destination");
    let root_entries = backend.read_directory("/home/runner").unwrap();
    assert!(!root_entries.iter().any(|entry| entry.name == "."));
    assert!(!root_entries.iter().any(|entry| entry.name == ".."));
    assert!(
        root_entries
            .iter()
            .any(|entry| entry.name == "ws10-renamed.txt")
    );
    backend.remove_file(renamed).expect("remove renamed file");
    let append_path = "/home/runner/ws10-append.txt";
    let first = backend
        .open(
            append_path,
            AccessMode::WriteOnly,
            OpenOptions {
                create: true,
                exclusive: true,
                append: true,
                ..OpenOptions::default()
            },
        )
        .expect("create append-mode file");
    assert_eq!(backend.write(first, 0, b"alpha"), Ok(5));
    backend.close(first).expect("close first append handle");
    let second = backend
        .open(
            append_path,
            AccessMode::WriteOnly,
            OpenOptions {
                append: true,
                ..OpenOptions::default()
            },
        )
        .expect("reopen file in append mode");
    assert_eq!(backend.write(second, 0, b"beta"), Ok(4));
    backend.close(second).expect("close second append handle");
    let reader = backend
        .open(append_path, AccessMode::ReadOnly, OpenOptions::default())
        .expect("reopen appended file for reading");
    let mut appended = [0u8; 16];
    let count = backend.read(reader, 0, &mut appended).unwrap();
    assert_eq!(&appended[..count], b"alphabeta");
    backend
        .close(reader)
        .expect("close append verification handle");
    backend
        .remove_file(append_path)
        .expect("remove append test file");
    let directory = "/home/runner/ws10-directory";
    backend
        .create_directory(directory, 0o750)
        .expect("create remote directory");
    assert_eq!(
        backend.metadata(directory).unwrap().mode & 0o777,
        0o750,
        "remote directory creation mode must be preserved"
    );
    let entries = backend.read_directory("/home/runner").unwrap();
    assert!(entries.iter().any(|entry| entry.name == "ws10-directory"));
    backend
        .remove_directory(directory)
        .expect("remove remote directory");
    assert!(
        matches!(
            backend.metadata("/outside"),
            Err(BackendError::PermissionDenied)
        ),
        "profile root must reject a path that resolves outside it"
    );
    let outside_link_metadata = backend.metadata("/home/runner/outside-link");
    assert!(
        matches!(outside_link_metadata, Err(BackendError::PermissionDenied)),
        "profile root must reject a symlink whose target escapes the root; got {outside_link_metadata:?}"
    );
    assert!(matches!(
        backend.open(
            "/home/runner/outside-link",
            AccessMode::ReadOnly,
            OpenOptions::default()
        ),
        Err(BackendError::PermissionDenied)
    ));
    assert_eq!(
        backend.metadata("/home/runner/dangling-link").unwrap().kind,
        RemoteObjectKind::Symlink,
        "LSTAT must still expose a dangling symlink inside the root"
    );
    backend
        .remove_file("/home/runner/dangling-link")
        .expect("remove dangling symlink without following it");
}
#[test]
#[ignore = "requires the dedicated live OpenSSH acceptance harness"]
fn rejects_unpinned_server_host_key() {
    let mut config = test_config();
    config.host_key_openssh = env::var("ORUN_SFTP_TEST_WRONG_HOST_KEY")
        .expect("workflow supplies a second, unrelated host key");
    assert!(matches!(
        Libssh2Backend::connect(config),
        Err(BackendError::Disconnected)
    ));
}
#[test]
#[ignore = "requires the dedicated live OpenSSH acceptance harness"]
fn rejects_invalid_password_after_host_key_verification() {
    let mut config = test_config();
    config.password = "definitely-not-the-test-password".to_owned();
    assert!(matches!(
        Libssh2Backend::connect(config),
        Err(BackendError::PermissionDenied)
    ));
}
