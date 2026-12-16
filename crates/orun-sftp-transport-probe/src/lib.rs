//! Compile-only target probe for the proposed outbound SSH/SFTP dependency stack.
//!
//! This crate deliberately performs no connection and opens no listener. Its purpose is to
//! prove that the Redox target can compile the networking, runtime, entropy and SSH/SFTP
//! dependency surfaces before the transport is adopted by the scheme daemon.

use std::{
    io,
    net::{SocketAddr, TcpStream, ToSocketAddrs},
    time::Duration,
};

/// Exercise Redox std DNS resolution without initiating a connection.
pub fn resolve_addresses(host: &str, port: u16) -> io::Result<Vec<SocketAddr>> {
    (host, port).to_socket_addrs().map(|addresses| addresses.collect())
}

/// Compile-check bounded blocking TCP connection support.
pub fn connect_with_timeout(
    address: SocketAddr,
    timeout: Duration,
) -> io::Result<TcpStream> {
    TcpStream::connect_timeout(&address, timeout)
}

/// Compile-check read/write deadline support on a connected stream.
pub fn set_io_timeouts(stream: &TcpStream, timeout: Duration) -> io::Result<()> {
    stream.set_read_timeout(Some(timeout))?;
    stream.set_write_timeout(Some(timeout))
}

/// Compile-check Tokio's TCP, timer and async I/O surface used by russh.
pub async fn tokio_connect_with_timeout(
    address: SocketAddr,
    timeout: Duration,
) -> io::Result<tokio::net::TcpStream> {
    tokio::time::timeout(timeout, tokio::net::TcpStream::connect(address))
        .await
        .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "TCP connect timed out"))?
}

/// Compile-check the operating-system entropy backend used by cryptographic dependencies.
pub fn secure_random_bytes() -> Result<[u8; 32], getrandom::Error> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes)?;
    Ok(bytes)
}

/// Force the SSH and SFTP client crates into this target's dependency graph.
pub fn ssh_dependency_types() -> (&'static str, &'static str) {
    (
        std::any::type_name::<russh::client::Config>(),
        std::any::type_name::<russh_sftp::client::rawsession::RawSftpSession>(),
    )
}

/// Re-export the production backend so this package's Redox build compiles it too.
pub use orun_sftp_russh::{ConnectionConfig, RusshBackend};
