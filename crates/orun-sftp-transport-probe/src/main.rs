use std::{
    env,
    process::ExitCode,
    time::Duration,
};

use orun_sftp_transport_probe::{
    resolve_addresses, secure_random_bytes, set_io_timeouts, tokio_connect_with_timeout,
    connect_with_timeout,
};
use tokio::runtime::Builder;

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let entropy = secure_random_bytes()?;
    println!("entropy: ready ({} bytes)", entropy.len());

    let mut args = env::args().skip(1);
    let Some(host) = args.next() else {
        println!("usage: orun-sftp-transport-probe <host> [port]");
        println!("pass no host to test only the guest entropy provider");
        return Ok(());
    };
    let port = args.next().map(|value| value.parse()).transpose()?.unwrap_or(22u16);
    if args.next().is_some() {
        return Err("unexpected extra arguments".into());
    }

    let addresses = resolve_addresses(&host, port)?;
    let address = addresses
        .into_iter()
        .find(|address| address.is_ipv4())
        .ok_or("DNS returned no IPv4 address; this Redox socket backend currently exposes AF_INET")?;
    println!("dns: {host}:{port} -> {address}");

    let timeout = Duration::from_secs(8);
    let stream = connect_with_timeout(address, timeout)?;
    set_io_timeouts(&stream, timeout)?;
    println!("std::net TCP: connected; read/write deadlines configured");
    drop(stream);

    let runtime = Builder::new_current_thread().enable_all().build()?;
    runtime.block_on(tokio_connect_with_timeout(address, timeout))?;
    println!("Tokio TCP: connected with bounded deadline");

    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("transport probe failed: {error}");
            ExitCode::FAILURE
        }
    }
}
