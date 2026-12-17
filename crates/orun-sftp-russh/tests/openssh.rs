use std::{env, time::Duration};

use orun_sftp_core::{
    AccessMode, BackendError, OpenOptions, RemoteFileSystem, RemoteObjectKind,
};
use orun_sftp_russh::{ConnectionConfig, RusshBackend};

fn test_config() -> Option<ConnectionConfig> {
    Some(ConnectionConfig {
        host: env::var("ORUN_SFTP_TEST_HOST").ok()?,
        port: env::var("ORUN_SFTP_TEST_PORT").ok()?.parse().ok()?,
        username: env::var("ORUN_SFTP_TEST_USERNAME").ok()?,
        password: env::var("ORUN_SFTP_TEST_PASSWORD").ok()?,
        host_key_openssh: env::var("ORUN_SFTP_TEST_HOST_KEY").ok()?,
        remote_root: "/home/runner".to_owned(),
        connect_timeout: Duration::from_secs(5),
        request_timeout: Duration::from_secs(5),
    })
}

#[test]
fn openssh_sftp_file_and_directory_round_trip() {
    let Some(config) = test_config() else {
        eprintln!("skipping OpenSSH integration test: test server environment is absent");
        return;
    };
    let mut backend = RusshBackend::connect(config).expect("connect to pinned OpenSSH server");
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
            },
        )
        .expect("create remote file exclusively");

    assert_eq!(backend.write(handle, 0, b"alpha"), Ok(5));
    let mut contents = [0u8; 8];
    assert_eq!(backend.read(handle, 0, &mut contents), Ok(5));
    assert_eq!(&contents[..5], b"alpha");
    assert_eq!(backend.read(handle, 5, &mut contents), Ok(0));
    assert_eq!(backend.metadata_handle(handle).unwrap().size, 5);

    backend.set_len(handle, 3).expect("truncate through FSETSTAT");
    assert_eq!(backend.metadata_handle(handle).unwrap().size, 3);
    match backend.sync(handle) {
        Ok(()) | Err(BackendError::Unsupported) => {}
        Err(error) => panic!("unexpected fsync result: {error:?}"),
    }
    backend.close(handle).expect("close remote handle");

    backend.rename(path, renamed).expect("rename remote file");
    assert_eq!(backend.metadata(renamed).unwrap().size, 3);
    let root_entries = backend.read_directory("/home/runner").unwrap();
    assert!(root_entries.iter().any(|entry| entry.name == "ws10-renamed.txt"));
    backend.remove_file(renamed).expect("remove renamed file");

    let directory = "/home/runner/ws10-directory";
    backend.create_directory(directory).expect("create remote directory");
    let entries = backend.read_directory("/home/runner").unwrap();
    assert!(entries.iter().any(|entry| entry.name == "ws10-directory"));
    backend.remove_directory(directory).expect("remove remote directory");

    // APPEND is an SFTP OPEN flag: writes must land at EOF even when the
    // caller supplies an offset of zero on a handle opened in append mode.
    let append_path = "/home/runner/ws10-append.txt";
    let append_handle = backend
        .open(
            append_path,
            AccessMode::WriteOnly,
            OpenOptions {
                create: true,
                exclusive: true,
                truncate: false,
                append: true,
            },
        )
        .expect("create remote append file");
    assert_eq!(backend.write(append_handle, 0, b"alpha"), Ok(5));
    backend.close(append_handle).expect("close first append handle");
    let append_handle = backend
        .open(
            append_path,
            AccessMode::WriteOnly,
            OpenOptions {
                create: false,
                exclusive: false,
                truncate: false,
                append: true,
            },
        )
        .expect("reopen remote file in append mode");
    assert_eq!(backend.write(append_handle, 0, b"beta"), Ok(4));
    backend.close(append_handle).expect("close second append handle");
    let append_handle = backend
        .open(append_path, AccessMode::ReadOnly, OpenOptions::default())
        .expect("read appended file");
    let mut appended = [0u8; 16];
    let count = backend.read(append_handle, 0, &mut appended).unwrap();
    assert_eq!(&appended[..count], b"alphabeta");
    backend.close(append_handle).expect("close append read handle");
    backend.remove_file(append_path).expect("remove append test file");

    assert!(
        matches!(
            backend.metadata("/outside"),
            Err(BackendError::PermissionDenied)
        ),
        "profile root must reject a path that resolves outside it"
    );
    assert!(
        matches!(
            backend.metadata("/home/runner/outside-link"),
            Err(BackendError::PermissionDenied)
        ),
        "profile root must reject a symlink whose target escapes the root"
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
fn rejects_unpinned_server_host_key() {
    let Some(mut config) = test_config() else {
        eprintln!("skipping host-key test: test server environment is absent");
        return;
    };
    config.host_key_openssh = env::var("ORUN_SFTP_TEST_WRONG_HOST_KEY")
        .expect("workflow supplies a second, unrelated host key");
    assert!(matches!(
        RusshBackend::connect(config),
        Err(BackendError::Disconnected)
    ));
}

#[test]
fn rejects_invalid_password_after_host_key_verification() {
    let Some(mut config) = test_config() else {
        eprintln!("skipping authentication test: test server environment is absent");
        return;
    };
    config.password = "definitely-not-the-test-password".to_owned();
    assert!(matches!(
        RusshBackend::connect(config),
        Err(BackendError::PermissionDenied)
    ));
}
