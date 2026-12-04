use crate::{
    config::Config,
    handler::{Handler, State},
};
use anyhow::Context;
use russh::server;
use socket2::{Domain, Protocol, Socket, Type};
use std::{
    net::{Shutdown, TcpStream as StdTcpStream},
    sync::Arc,
    time::Duration,
};
use tokio::{
    net::{TcpListener, TcpStream},
    sync::{Semaphore, watch},
    task::JoinSet,
};
use tokio_util::task::TaskTracker;

struct ConnectionSocket(StdTcpStream);
impl Drop for ConnectionSocket {
    fn drop(&mut self) {
        let _ = self.0.shutdown(Shutdown::Both);
    }
}

async fn connection(
    stream: TcpStream,
    settings: Arc<server::Config>,
    state: Arc<State>,
) -> anyhow::Result<()> {
    // Closing this clone on cancellation also closes russh's spawned session
    // task, ensuring Handler::drop cancels and reaps the TUI child.
    let stream = stream.into_std()?;
    let _socket = ConnectionSocket(stream.try_clone()?);
    let stream = TcpStream::from_std(stream)?;
    let (started, mut started_rx) = watch::channel(false);
    let handler = Handler::new(state.clone(), started);
    let setup = state.config.setup_duration();
    let deadline = tokio::time::Instant::now() + setup;
    let session =
        tokio::time::timeout_at(deadline, server::run_stream(settings, stream, handler)).await??;
    tokio::pin!(session);
    tokio::select! {
        result = &mut session => return result,
        changed = started_rx.changed() => { changed?; }
        _ = tokio::time::sleep_until(deadline) => anyhow::bail!("SSH setup timed out"),
    }
    // No abandoned transport remains forever after the child stops. Child
    // lifetime itself is enforced by the PTY supervisor, at exactly the limit.
    tokio::time::timeout(
        state.config.session_duration() + Duration::from_secs(5),
        session,
    )
    .await??;
    Ok(())
}

pub(crate) async fn run(config: Config) -> anyhow::Result<()> {
    let key = config.load_key()?;
    config.binary()?;
    let address = config.address();
    let socket = Socket::new(
        if address.is_ipv6() {
            Domain::IPV6
        } else {
            Domain::IPV4
        },
        Type::STREAM,
        Some(Protocol::TCP),
    )?;
    socket.set_reuse_address(true)?;
    if address.is_ipv6() {
        socket.set_only_v6(true)?;
    }
    socket.set_nonblocking(true)?;
    socket
        .bind(&address.into())
        .with_context(|| format!("bind {address}"))?;
    socket.listen(64)?;
    let listener = TcpListener::from_std(socket.into())?;
    let settings = Arc::new(server::Config {
        keys: vec![key],
        auth_rejection_time: Duration::from_millis(100),
        auth_rejection_time_initial: Some(Duration::ZERO),
        max_auth_attempts: 3,
        inactivity_timeout: None,
        window_size: 262144,
        channel_buffer_size: 8,
        event_buffer_size: 16,
        nodelay: true,
        ..Default::default()
    });
    eprintln!(
        "Portfolio SSH listening on {}; {} sessions, {} seconds per session",
        listener.local_addr()?,
        config.max_sessions,
        config.session_seconds
    );
    let connections = Arc::new(Semaphore::new(config.max_connections));
    let state = Arc::new(State {
        sessions: Arc::new(Semaphore::new(config.max_sessions)),
        children: TaskTracker::new(),
        config,
    });
    let mut clients = JoinSet::new();
    let shutdown = shutdown_signal();
    tokio::pin!(shutdown);
    loop {
        tokio::select! {
            _ = &mut shutdown => break,
            Some(_) = clients.join_next(), if !clients.is_empty() => {},
            accepted = listener.accept() => {
                let (stream,_) = accepted?;
                if let Err(error) = stream.set_nodelay(settings.nodelay) {
                    eprintln!("Could not set TCP_NODELAY: {error}");
                }
                let Ok(permit) = connections.clone().try_acquire_owned() else { drop(stream); continue; };
                let settings = settings.clone();
                let state = state.clone();
                clients.spawn(async move {
                    let _permit = permit;
                    if let Err(error) = connection(stream,settings,state).await { eprintln!("SSH connection closed: {error}"); }
                });
            }
        }
    }
    clients.abort_all();
    while clients.join_next().await.is_some() {}
    // Give closed transport tasks a chance to drop their handlers before
    // waiting for their tracked child supervisors. No key rotation on restart.
    tokio::time::sleep(Duration::from_millis(50)).await;
    state.children.close();
    state.children.wait().await;
    Ok(())
}

async fn shutdown_signal() {
    let mut terminate = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        .expect("install SIGTERM handler");
    tokio::select! { _ = tokio::signal::ctrl_c() => {}, _ = terminate.recv() => {} }
}
