# Redox SSH/SFTP transport compatibility probe

This is a deliberately small guest-side diagnostic, not the SFTP filesystem daemon.

It checks the Redox entropy provider and, when given a host, exercises DNS resolution, selects an IPv4 result (the inspected Redox libc socket backend currently exposes AF_INET), then tests a bounded `std::net::TcpStream` connection with read/write deadlines and a bounded Tokio TCP connection.

Build for Redox with the repository's WS-10 adapter workflow. In a booted Redox guest:

```sh
orun-sftp-transport-probe
orun-sftp-transport-probe <ssh-host> [port]
```

The first command checks entropy only. The second also attempts outbound TCP to the supplied endpoint (port 22 by default). It does not authenticate, perform SSH key exchange, start a listener, expose local files, or transfer data. A successful run proves only that these guest runtime primitives work; SFTP interoperability is a separate test.
