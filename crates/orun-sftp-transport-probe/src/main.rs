use std::{
    borrow::Cow,
    env,
    future::{poll_fn, Future},
    pin::Pin,
    process::ExitCode,
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        mpsc,
        Arc,
    },
    task::{Context, Poll, Wake, Waker},
    thread,
    time::Duration,
};

use russh::{
    client::{self, Handler},
    keys::{PublicKey, PublicKeyOrCertificate},
};
use tokio::{net::TcpStream, runtime::Builder};

struct ProbeHandler {
    expected_host_key: PublicKey,
}

impl Handler for ProbeHandler {
    type Error = russh::Error;

    async fn check_server_key(
        &mut self,
        presented: &PublicKeyOrCertificate,
    ) -> Result<bool, Self::Error> {
        let accepted = presented.certificate().is_none()
            && presented.public_key().key_data() == self.expected_host_key.key_data();
        println!("RUSSH_PROBE host_key={}", if accepted { "accepted" } else { "rejected" });
        Ok(accepted)
    }

    async fn kex_done(
        &mut self,
        _shared_secret: Option<&[u8]>,
        _names: &russh::Names,
        _session: &mut client::Session,
    ) -> Result<(), Self::Error> {
        println!("RUSSH_PROBE kex_callback=entered");
        println!("RUSSH_PROBE kex_callback=completed");
        Ok(())
    }
}

struct PollTrace<F> {
    inner: Pin<Box<F>>,
    active: Arc<AtomicBool>,
    polls: Arc<AtomicUsize>,
    pending: Arc<AtomicUsize>,
    completed: Arc<AtomicBool>,
    wakes: Arc<AtomicUsize>,
}

struct CountingWake {
    inner: Waker,
    wakes: Arc<AtomicUsize>,
}

impl Wake for CountingWake {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.wakes.fetch_add(1, Ordering::SeqCst);
        self.inner.wake_by_ref();
    }
}

impl<F: Future> Future for PollTrace<F> {
    type Output = F::Output;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();
        this.active.store(true, Ordering::SeqCst);
        this.polls.fetch_add(1, Ordering::SeqCst);
        let traced_waker = Waker::from(Arc::new(CountingWake {
            inner: cx.waker().clone(),
            wakes: Arc::clone(&this.wakes),
        }));
        let mut traced_context = Context::from_waker(&traced_waker);
        let result = this.inner.as_mut().poll(&mut traced_context);
        this.active.store(false, Ordering::SeqCst);
        match &result {
            Poll::Pending => {
                this.pending.fetch_add(1, Ordering::SeqCst);
            }
            Poll::Ready(_) => this.completed.store(true, Ordering::SeqCst),
        }
        result
    }
}

fn spawn_poll_watchdog(
    active: Arc<AtomicBool>,
    polls: Arc<AtomicUsize>,
    pending: Arc<AtomicUsize>,
    completed: Arc<AtomicBool>,
    wakes: Arc<AtomicUsize>,
    heartbeat: Arc<AtomicUsize>,
) -> (mpsc::Sender<()>, thread::JoinHandle<()>) {
    let (stop_tx, stop_rx) = mpsc::channel();
    let handle = thread::spawn(move || {
        if stop_rx.recv_timeout(Duration::from_secs(6)).is_err() {
            println!(
                "RUSSH_PROBE watchdog=deadline poll_active={} polls={} pending={} wakes={} heartbeat={} completed={}",
                active.load(Ordering::SeqCst),
                polls.load(Ordering::SeqCst),
                pending.load(Ordering::SeqCst),
                wakes.load(Ordering::SeqCst),
                heartbeat.load(Ordering::SeqCst),
                completed.load(Ordering::SeqCst),
            );
        } else {
            println!("RUSSH_PROBE watchdog=stopped");
        }
    });
    (stop_tx, handle)
}

fn required(name: &str) -> Result<String, Box<dyn std::error::Error>> {
    env::var(name).map_err(|_| format!("missing required environment variable {name}").into())
}

async fn verify_tokio_timer() -> Result<(), Box<dyn std::error::Error>> {
    println!("RUSSH_PROBE tokio_timer=starting");
    tokio::time::timeout(
        Duration::from_secs(2),
        tokio::time::sleep(Duration::from_millis(50)),
    )
    .await
    .map_err(|_| "Tokio timer preflight timed out")?;
    println!("RUSSH_PROBE tokio_timer=completed");
    Ok(())
}

async fn verify_executor_wake() -> Result<(), Box<dyn std::error::Error>> {
    println!("RUSSH_PROBE executor_wake=starting");
    let polls = Arc::new(AtomicUsize::new(0));
    let observed = Arc::clone(&polls);
    tokio::time::timeout(
        Duration::from_secs(2),
        poll_fn(move |cx| {
            if observed.fetch_add(1, Ordering::SeqCst) == 0 {
                cx.waker().wake_by_ref();
                Poll::Pending
            } else {
                Poll::Ready(())
            }
        }),
    )
    .await
    .map_err(|_| "Tokio executor did not repoll a self-woken future")?;
    println!(
        "RUSSH_PROBE executor_wake=completed polls={}",
        polls.load(Ordering::SeqCst)
    );
    Ok(())
}

async fn connect_and_authenticate() -> Result<(), Box<dyn std::error::Error>> {
    let host = required("ORUN_RUSSH_PROBE_HOST")?;
    let port: u16 = env::var("ORUN_RUSSH_PROBE_PORT")
        .unwrap_or_else(|_| "2222".to_owned()).parse()?;
    let username = required("ORUN_RUSSH_PROBE_USERNAME")?;
    let password = required("ORUN_RUSSH_PROBE_PASSWORD")?;
    let host_key_line = required("ORUN_RUSSH_PROBE_HOST_KEY")?;
    let expected_host_key = PublicKey::from_openssh(&host_key_line)?;

    let timeout = Duration::from_secs(8);
    println!("RUSSH_PROBE tcp_connect=starting");
    let stream = tokio::time::timeout(timeout, TcpStream::connect((host.as_str(), port))).await??;
    println!("RUSSH_PROBE tcp_connect=completed");

    let mut config = client::Config::default();
    let disable_ext_info = env::var("ORUN_RUSSH_PROBE_DISABLE_EXT_INFO")
        .map(|value| value == "1" || value.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    if disable_ext_info {
        let mut kex = config.preferred.kex.to_vec();
        kex.retain(|algorithm| {
            *algorithm != russh::kex::EXTENSION_SUPPORT_AS_CLIENT
                && *algorithm != russh::kex::EXTENSION_SUPPORT_AS_SERVER
        });
        config.preferred.kex = Cow::Owned(kex);
    }
    println!("RUSSH_PROBE ext_info={}", if disable_ext_info { "disabled" } else { "enabled" });
    println!("RUSSH_PROBE connect_stream=starting");

    let active = Arc::new(AtomicBool::new(false));
    let polls = Arc::new(AtomicUsize::new(0));
    let pending = Arc::new(AtomicUsize::new(0));
    let completed = Arc::new(AtomicBool::new(false));
    let wakes = Arc::new(AtomicUsize::new(0));
    let heartbeat = Arc::new(AtomicUsize::new(0));
    let heartbeat_task_count = Arc::clone(&heartbeat);
    let heartbeat_task = tokio::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_millis(100)).await;
            heartbeat_task_count.fetch_add(1, Ordering::SeqCst);
        }
    });
    let (watchdog_stop, watchdog) = spawn_poll_watchdog(
        Arc::clone(&active),
        Arc::clone(&polls),
        Arc::clone(&pending),
        Arc::clone(&completed),
        Arc::clone(&wakes),
        Arc::clone(&heartbeat),
    );
    let traced_connect = PollTrace {
        inner: Box::pin(client::connect_stream(
            Arc::new(config),
            stream,
            ProbeHandler { expected_host_key },
        )),
        active,
        polls,
        pending,
        completed,
        wakes,
    };
    let connect_result = tokio::time::timeout(timeout, traced_connect).await;
    let _ = watchdog_stop.send(());
    let _ = watchdog.join();
    heartbeat_task.abort();

    let mut session = match connect_result {
        Err(_) => return Err("RUSSH_PROBE connect_stream=timeout".into()),
        Ok(Err(error)) => return Err(format!("connect_stream failed: {error}").into()),
        Ok(Ok(session)) => session,
    };
    println!("RUSSH_PROBE connect_stream=returned");

    println!("RUSSH_PROBE authentication=starting");
    let auth = tokio::time::timeout(timeout, session.authenticate_password(&username, &password)).await??;
    println!("RUSSH_PROBE authentication={}", if auth.success() { "accepted" } else { "rejected" });
    if !auth.success() {
        return Err("password authentication rejected".into());
    }
    Ok(())
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let entropy = orun_sftp_transport_probe::secure_random_bytes()?;
    println!("RUSSH_PROBE entropy=ready bytes={}", entropy.len());
    let runtime_mode = env::var("ORUN_RUSSH_PROBE_RUNTIME")
        .unwrap_or_else(|_| "current_thread".to_owned());
    let runtime = match runtime_mode.as_str() {
        "current_thread" => Builder::new_current_thread().enable_all().build()?,
        "multi_thread" => Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()?,
        other => return Err(format!("unsupported probe runtime: {other}").into()),
    };
    println!("RUSSH_PROBE runtime={runtime_mode}");
    runtime.block_on(async {
        verify_tokio_timer().await?;
        verify_executor_wake().await?;
        connect_and_authenticate().await
    })
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => {
            println!("RUSSH_PROBE result=PASS");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("RUSSH_PROBE result=FAIL error={error}");
            ExitCode::FAILURE
        }
    }
}
