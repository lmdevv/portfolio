use crate::{
    config::{Config, terminal_name, terminal_size, valid_route},
    pty::{self, Running},
};
use portable_pty::PtySize;
use russh::{
    Channel, ChannelId,
    server::{self, Msg, Session},
};
use std::sync::{Arc, Mutex};
use tokio::sync::{OwnedSemaphorePermit, Semaphore, watch};
use tokio_util::task::TaskTracker;

pub(crate) struct State {
    pub config: Config,
    pub sessions: Arc<Semaphore>,
    pub children: TaskTracker,
}

pub(crate) struct Handler {
    state: Arc<State>,
    channel: Option<ChannelId>,
    pending: Option<Mutex<Option<OwnedSemaphorePermit>>>,
    terminal: String,
    size: PtySize,
    has_pty: bool,
    running: Option<Running>,
    started: watch::Sender<bool>,
}

impl Handler {
    pub fn new(state: Arc<State>, started: watch::Sender<bool>) -> Self {
        Self {
            state,
            channel: None,
            pending: None,
            terminal: "xterm-256color".into(),
            size: terminal_size(80, 24),
            has_pty: false,
            running: None,
            started,
        }
    }
    fn stop(&mut self) {
        self.running.take();
        if let Some(pending) = &self.pending {
            pending.lock().unwrap().take();
        }
    }
    fn launch(
        &mut self,
        channel: ChannelId,
        route: &str,
        session: &mut Session,
    ) -> anyhow::Result<()> {
        if self.channel != Some(channel) || !self.has_pty || self.running.is_some() {
            session.channel_failure(channel)?;
            return Ok(());
        }
        let permit = self
            .pending
            .as_ref()
            .and_then(|pending| pending.lock().unwrap().take());
        let Some(permit) = permit else {
            session.channel_failure(channel)?;
            return Ok(());
        };
        self.running = Some(pty::spawn(
            &self.state,
            route,
            &self.terminal,
            self.size,
            permit,
            session.handle(),
            channel,
        )?);
        self.started.send_replace(true);
        session.channel_success(channel)?;
        Ok(())
    }
}

impl server::Handler for Handler {
    type Error = anyhow::Error;

    async fn auth_none(&mut self, _: &str) -> Result<server::Auth, Self::Error> {
        // Usernames never select an OS account. systemd fixes the service user.
        Ok(server::Auth::Accept)
    }
    async fn channel_open_session(
        &mut self,
        channel: Channel<Msg>,
        reply: server::ChannelOpenHandle,
        _: &mut Session,
    ) -> Result<(), Self::Error> {
        // One app per connection. All other SSH channel types remain rejected
        // by russh's default handlers, including forwarding and X11.
        if self.channel.is_some() {
            return Ok(());
        }
        let Ok(permit) = self.state.sessions.clone().try_acquire_owned() else {
            return Ok(());
        };
        self.channel = Some(channel.id());
        self.pending = Some(Mutex::new(Some(permit)));
        reply.accept().await;
        Ok(())
    }
    async fn pty_request(
        &mut self,
        channel: ChannelId,
        term: &str,
        cols: u32,
        rows: u32,
        _: u32,
        _: u32,
        _: &[(russh::Pty, u32)],
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        if self.channel == Some(channel) && self.running.is_none() && !self.has_pty {
            self.size = terminal_size(cols, rows);
            self.terminal = terminal_name(term).into();
            self.has_pty = true;
            session.channel_success(channel)?;
        } else {
            session.channel_failure(channel)?;
        }
        Ok(())
    }
    async fn window_change_request(
        &mut self,
        channel: ChannelId,
        cols: u32,
        rows: u32,
        _: u32,
        _: u32,
        _: &mut Session,
    ) -> Result<(), Self::Error> {
        if self.channel == Some(channel) {
            self.size = terminal_size(cols, rows);
            if let Some(running) = &self.running {
                running.master.resize(self.size)?;
            }
        }
        Ok(())
    }
    async fn shell_request(
        &mut self,
        channel: ChannelId,
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        self.launch(channel, "", session)
    }
    async fn exec_request(
        &mut self,
        channel: ChannelId,
        bytes: &[u8],
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        match std::str::from_utf8(bytes) {
            Ok(route) if valid_route(route) => self.launch(channel, route, session),
            _ => {
                session.channel_failure(channel)?;
                session.data(
                    channel,
                    b"Only portfolio page paths are accepted.\r\n".to_vec(),
                )?;
                session.exit_status_request(channel, 1)?;
                session.close(channel)?;
                self.stop();
                Ok(())
            }
        }
    }
    async fn data(
        &mut self,
        channel: ChannelId,
        bytes: &[u8],
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        if self.channel == Some(channel)
            && let Some(running) = &self.running
            && (bytes.len() > 32768 || running.input.try_send(bytes.to_vec()).is_err())
        {
            session.close(channel)?;
            self.stop();
        }
        Ok(())
    }
    async fn subsystem_request(
        &mut self,
        channel: ChannelId,
        _: &str,
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        session.channel_failure(channel)?;
        session.close(channel)?;
        self.stop();
        Ok(())
    }
    async fn env_request(
        &mut self,
        channel: ChannelId,
        _: &str,
        _: &str,
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        session.channel_failure(channel)?;
        Ok(())
    }
    async fn channel_close(
        &mut self,
        channel: ChannelId,
        _: &mut Session,
    ) -> Result<(), Self::Error> {
        if self.channel == Some(channel) {
            self.stop();
        }
        Ok(())
    }
    async fn channel_eof(
        &mut self,
        channel: ChannelId,
        _: &mut Session,
    ) -> Result<(), Self::Error> {
        if self.channel == Some(channel) {
            self.stop();
        }
        Ok(())
    }
}
