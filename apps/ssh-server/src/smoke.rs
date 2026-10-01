use crate::config::Config;
use anyhow::{Context, ensure};
use russh::{
    ChannelMsg, Disconnect, client,
    keys::{PublicKey, PublicKeyOrCertificate},
};
use std::{sync::Arc, time::Duration};

struct Probe {
    host_key: PublicKey,
}
impl client::Handler for Probe {
    type Error = russh::Error;
    async fn check_server_key(
        &mut self,
        key: &PublicKeyOrCertificate,
    ) -> Result<bool, Self::Error> {
        Ok(matches!(key, PublicKeyOrCertificate::PublicKey { key, .. } if *key == self.host_key))
    }
}

pub(crate) async fn check(config: &Config) -> anyhow::Result<()> {
    let address = config.probe_address();
    ensure!(
        address.ip().is_loopback(),
        "health checks only connect to loopback"
    );
    let host_key = config.load_key()?.public_key().clone();
    tokio::time::timeout(Duration::from_secs(15), async {
        let mut connection = client::connect(
            Arc::new(client::Config::default()),
            address,
            Probe { host_key },
        )
        .await
        .context("connect to local SSH service")?;
        ensure!(
            connection.authenticate_none("portfolio").await?.success(),
            "anonymous portfolio authentication failed"
        );
        let mut channel = connection.channel_open_session().await?;
        channel
            .request_pty(true, "xterm-256color", 100, 30, 0, 0, &[])
            .await?;
        channel.request_shell(true).await?;
        let mut tail = Vec::new();
        let mut rendered = false;
        let mut status = None;
        while let Some(message) = channel.wait().await {
            match message {
                ChannelMsg::Data { data } => {
                    let previous = tail.len();
                    tail.extend_from_slice(&data);
                    for (position, window) in tail.windows(4).enumerate() {
                        if window == b"\x1b[6n" && position + 4 > previous {
                            channel.data(&b"\x1b[1;1R"[..]).await?;
                        }
                        if window == b"\x1b[5n" && position + 4 > previous {
                            channel.data(&b"\x1b[6;20;10t\x1b[0n"[..]).await?;
                        }
                    }
                    if !rendered && tail.windows(8).any(|window| window == b"\x1b[?2026l") {
                        rendered = true;
                        channel.data(&b"q"[..]).await?;
                    }
                    if tail.len() > 64 {
                        tail.drain(..tail.len() - 64);
                    }
                }
                ChannelMsg::ExitStatus { exit_status } => {
                    status = Some(exit_status);
                    break;
                }
                ChannelMsg::Close => break,
                _ => {}
            }
        }
        ensure!(rendered, "TUI did not render a completed terminal frame");
        ensure!(status == Some(0), "TUI exited with status {status:?}");
        let _ = connection
            .disconnect(Disconnect::ByApplication, "Probe complete", "en")
            .await;
        println!("Portfolio SSH health check passed: pinned host key, terminal frame, clean exit");
        Ok(())
    })
    .await
    .context("local SSH health check timed out")?
}
