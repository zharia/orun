use std::{env, time::Duration};

use orun_sftp_core::{AccessMode, BackendError, OpenOptions, RemoteFileSystem, RemoteObjectKind};
use orun_sftp_libssh2::{ConnectionConfig, Libssh2Backend};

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
            },
        )
        .expect("create remote file exclusively");

    assert_eq!(backend.write(handle, 0, b"alpha"), Ok(5));
    let mut contents = [0u8; 8];
    assert_eq!(backend.read(handle, 0, &mut contents), Ok(5));
    assert_eq!(&contents[..5], b"alpha");
    assert_eq!(backend.read(handle, 5, &mut contents), Ok(0));
    assert_eq!(backend.metadata_handle(handle).unwrap().size, 5);

    backend
        .set_len(handle, 3)
        .expect("truncate through FSETSTAT");
    assert_eq!(backend.metadata_handle(handle).unwrap().size, 3);
    match backend.sync(handle) {
        Ok(()) | Err(BackendError::Unsupported) => {}
        Err(error) => panic!("unexpected fsync result: {error:?}"),
    }
    backend.close(handle).expect("close remote handle");

    backend.rename(path, renamed).expect("rename remote file");
    assert_eq!(backend.metadata(renamed).unwrap().size, 3);
    let root_entries = backend.read_directory("/home/runner").unwrap();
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
        .create_directory(directory)
        .expect("create remote directory");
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
#[ignore = "requires the dedicated live OpenSSH acceptance harness"]
fn rejects_unpinned_server_host_key() {
    let mut config = test_config();
    config.host_key_openssh = env::var("ORUN_SFTP_TEST_WRONG_HOST_KEY")
        .expect("workflow supplies a second, unrelated host key");
    assert!(matches!(
        RusshBackend::connect(config),
        Err(BackendError::Disconnected)
    ));
}

#[test]
#[ignore = "requires the dedicated live OpenSSH acceptance harness"]
fn rejects_invalid_password_after_host_key_verification() {
    let mut config = test_config();
    config.password = "definitely-not-the-test-password".to_owned();
    assert!(matches!(
        RusshBackend::connect(config),
        Err(BackendError::PermissionDenied)
    ));
}


/// Exercises Russh directly, without the filesystem adapter. This is the
/// fast discriminator for the guest's post-KEX stall: runtime scheduler and
/// EXT_INFO negotiation are varied independently against the same OpenSSH
/// server, and the test stops at the authentication boundary.
#[test]
#[ignore = "requires the dedicated live OpenSSH acceptance harness"]
fn russh_connect_stream_kex_runtime_and_ext_info_matrix() {
    use std::{
        borrow::Cow,
        error::Error,
        sync::{
            Arc,
            atomic::{AtomicBool, Ordering},
        },
    };

    use russh::{
        client::{self, Handler},
        keys::{PublicKey, PublicKeyOrCertificate},
    };
    use tokio::runtime::Builder;

    struct ProbeHandler {
        expected: PublicKey,
        kex_completed: Arc<AtomicBool>,
    }

    impl Handler for ProbeHandler {
        type Error = Box<dyn Error + Send + Sync>;

        async fn check_server_key(
            &mut self,
            presented: &PublicKeyOrCertificate,
        ) -> Result<bool, Self::Error> {
            Ok(presented.certificate().is_none()
                && presented.public_key().key_data() == self.expected.key_data())
        }

        async fn kex_done(
            &mut self,
            _shared_secret: Option<&[u8]>,
            _names: &russh::Names,
            _session: &mut client::Session,
        ) -> Result<(), Self::Error> {
            self.kex_completed.store(true, Ordering::SeqCst);
            Ok(())
        }
    }

    let host = env::var("ORUN_SFTP_TEST_HOST").expect("SFTP test host");
    let port: u16 = env::var("ORUN_SFTP_TEST_PORT")
        .expect("SFTP test port")
        .parse()
        .expect("valid SFTP test port");
    let username = env::var("ORUN_SFTP_TEST_USERNAME").expect("SFTP test username");
    let password = env::var("ORUN_SFTP_TEST_PASSWORD").expect("SFTP test password");
    let expected = PublicKey::from_openssh(
        &env::var("ORUN_SFTP_TEST_HOST_KEY").expect("pinned SFTP host key"),
    )
    .expect("valid pinned host key");

    for multi_thread in [false, true] {
        for disable_ext_info in [false, true] {
            let runtime = if multi_thread {
                Builder::new_multi_thread()
                    .worker_threads(2)
                    .enable_all()
                    .build()
                    .expect("build multi-thread Tokio runtime")
            } else {
                Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .expect("build current-thread Tokio runtime")
            };

            runtime.block_on(async {
                let mut config = client::Config::default();
                if disable_ext_info {
                    let mut kex = config.preferred.kex.to_vec();
                    kex.retain(|algorithm| {
                        *algorithm != russh::kex::EXTENSION_SUPPORT_AS_CLIENT
                            && *algorithm != russh::kex::EXTENSION_SUPPORT_AS_SERVER
                    });
                    config.preferred.kex = Cow::Owned(kex);
                }

                let kex_completed = Arc::new(AtomicBool::new(false));
                let handler = ProbeHandler {
                    expected: expected.clone(),
                    kex_completed: kex_completed.clone(),
                };
                let stream = tokio::time::timeout(
                    Duration::from_secs(5),
                    tokio::net::TcpStream::connect((host.as_str(), port)),
                )
                .await
                .expect("TCP connect timeout")
                .expect("connect to OpenSSH");

                let mut ssh = tokio::time::timeout(
                    Duration::from_secs(5),
                    client::connect_stream(Arc::new(config), stream, handler),
                )
                .await
                .unwrap_or_else(|_| panic!(
                    "connect_stream stalled: runtime={}, ext_info_disabled={disable_ext_info}",
                    if multi_thread { "multi-thread" } else { "current-thread" }
                ))
                .unwrap_or_else(|error| panic!(
                    "connect_stream failed: runtime={}, ext_info_disabled={disable_ext_info}: {error}",
                    if multi_thread { "multi-thread" } else { "current-thread" }
                ));

                assert!(
                    kex_completed.load(Ordering::SeqCst),
                    "connect_stream returned without the KEX callback: runtime={}, ext_info_disabled={disable_ext_info}",
                    if multi_thread { "multi-thread" } else { "current-thread" }
                );

                let auth = tokio::time::timeout(
                    Duration::from_secs(5),
                    ssh.authenticate_password(&username, &password),
                )
                .await
                .expect("password authentication timed out")
                .expect("password authentication protocol failed");
                assert!(
                    auth.success(),
                    "OpenSSH rejected valid credentials: runtime={}, ext_info_disabled={disable_ext_info}",
                    if multi_thread { "multi-thread" } else { "current-thread" }
                );

                eprintln!(
                    "RUSSH_PROBE_PASS runtime={} ext_info_disabled={disable_ext_info} kex_callback=true connect_stream_returned=true password_auth=true",
                    if multi_thread { "multi-thread" } else { "current-thread" }
                );
            });
            drop(runtime);
        }
    }
}
