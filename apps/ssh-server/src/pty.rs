use crate::handler::State;
use anyhow::Context;
use nix::fcntl::{FcntlArg, OFlag, fcntl};
use portable_pty::{CommandBuilder, MasterPty, PtySize, native_pty_system};
use russh::{ChannelId, Disconnect, server::Handle};
use std::{
    fs::File,
    io::{Read, Write},
    os::fd::BorrowedFd,
    sync::Arc,
    time::Duration,
};
use tokio::{
    io::unix::AsyncFd,
    sync::{OwnedSemaphorePermit, mpsc, watch},
};

pub(crate) struct Running {
    pub master: Box<dyn MasterPty + Send>,
    pub input: mpsc::Sender<Vec<u8>>,
    cancel: watch::Sender<bool>,
}
impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.cancel.send(true);
    }
}

pub(crate) fn spawn(
    state: &State,
    route: &str,
    term: &str,
    size: PtySize,
    permit: OwnedSemaphorePermit,
    handle: Handle,
    channel: ChannelId,
) -> anyhow::Result<Running> {
    let config = &state.config;
    let pair = native_pty_system().openpty(size)?;
    let mut command = CommandBuilder::new(config.binary()?);
    if !route.is_empty() {
        command.arg(route);
    }
    command.arg("--no-motion");
    command.env_clear();
    command.env("TERM", term);
    command.env("COLORTERM", "truecolor");
    command.env("LANG", "C.UTF-8");
    command.env("SSH_CONNECTION", "portfolio-gateway");
    command.env("PORTFOLIO_MOTION", "0");
    command.cwd(std::env::temp_dir());

    let raw = pair
        .master
        .as_raw_fd()
        .context("PTY backend has no Unix file descriptor")?;
    // SAFETY: the master owns this descriptor throughout the borrow. Cloning
    // creates an independently owned descriptor before the master can move.
    let fd = unsafe { BorrowedFd::borrow_raw(raw) }.try_clone_to_owned()?;
    let flags = OFlag::from_bits_truncate(fcntl(&fd, FcntlArg::F_GETFL)?);
    fcntl(&fd, FcntlArg::F_SETFL(flags | OFlag::O_NONBLOCK))?;
    let fd = Arc::new(AsyncFd::new(File::from(fd))?);
    let mut child = pair.slave.spawn_command(command)?;
    drop(pair.slave);
    let mut killer = child.clone_killer();
    let (input, mut input_rx) = mpsc::channel::<Vec<u8>>(8);
    let (cancel, mut cancel_rx) = watch::channel(false);
    let mut exited = tokio::task::spawn_blocking(move || child.wait());
    let duration = config.session_duration();

    state.children.spawn(async move {
        // The permit stays here until the child has been killed AND reaped.
        // Closing a channel cannot temporarily exceed the process limit.
        let _permit = permit;
        let output = async {
            let mut buffer = [0u8; 32768];
            loop {
                let mut ready = fd.readable().await?;
                match ready.try_io(|inner| inner.get_ref().read(&mut buffer)) {
                    Ok(Ok(0)) => return Ok::<(), anyhow::Error>(()),
                    Ok(Ok(count)) => handle
                        .data(channel, buffer[..count].to_vec())
                        .await
                        .map_err(|_| anyhow::anyhow!("SSH output closed"))?,
                    Ok(Err(error)) => return Err(error.into()),
                    Err(_) => continue,
                }
            }
        };
        let input = async {
            while let Some(data) = input_rx.recv().await {
                let mut offset = 0;
                while offset < data.len() {
                    let mut ready = fd.writable().await?;
                    match ready.try_io(|inner| inner.get_ref().write(&data[offset..])) {
                        Ok(Ok(0)) => anyhow::bail!("PTY input closed"),
                        Ok(Ok(count)) => offset += count,
                        Ok(Err(error)) => return Err(error.into()),
                        Err(_) => continue,
                    }
                }
            }
            Ok::<(), anyhow::Error>(())
        };
        tokio::pin!(output, input);
        let mut timed_out = false;
        let mut output_finished = false;
        let result = tokio::select! {
            result = &mut exited => Some(result),
            _ = cancel_rx.changed() => None,
            _ = tokio::time::sleep(duration) => { timed_out = true; None },
            _ = &mut input => None,
            _ = &mut output => { output_finished = true; None },
        };
        let result = match result {
            Some(result) => result,
            None => {
                let _ = tokio::task::spawn_blocking(move || killer.kill()).await;
                exited.await
            }
        };
        let status = result
            .ok()
            .and_then(Result::ok)
            .map(|status| status.exit_code())
            .unwrap_or(1);
        // Flush remaining PTY output without letting a stalled reader hold a slot forever.
        if !output_finished {
            let _ = tokio::time::timeout(Duration::from_millis(500), &mut output).await;
        }
        let _ = tokio::time::timeout(Duration::from_secs(1), async {
            if timed_out {
                let _ = handle
                    .data(
                        channel,
                        b"\r\nSession time limit reached. Please reconnect.\r\n".to_vec(),
                    )
                    .await;
            }
            let _ = handle.exit_status_request(channel, status).await;
            let _ = handle.eof(channel).await;
            let _ = handle.close(channel).await;
            let _ = handle
                .disconnect(
                    Disconnect::ByApplication,
                    "Portfolio session finished".into(),
                    "en".into(),
                )
                .await;
        })
        .await;
    });
    Ok(Running {
        master: pair.master,
        input,
        cancel,
    })
}
