use anyhow::{Context, ensure};
use clap::Parser;
use russh::keys::{Algorithm, PrivateKey};
use std::{
    fs,
    io::Write,
    net::{IpAddr, Ipv6Addr, SocketAddr},
    path::PathBuf,
    time::Duration,
};

#[derive(Clone, Debug, Parser)]
#[command(
    version,
    about = "Public SSH endpoint for the portfolio TUI; no shell or forwarding"
)]
pub(crate) struct Config {
    #[arg(long, env = "PORTFOLIO_BIND", default_value = "::")]
    pub bind: IpAddr,
    #[arg(long, env = "PORTFOLIO_PORT", default_value_t = 22)]
    pub port: u16,
    #[arg(long, env = "PORTFOLIO_BINARY")]
    pub binary: Option<PathBuf>,
    #[arg(
        long,
        env = "PORTFOLIO_HOST_KEY",
        default_value = "/var/lib/portfolio/ssh_host_ed25519_key"
    )]
    pub host_key: PathBuf,
    #[arg(long, env = "PORTFOLIO_MAX_SESSIONS", default_value_t = 4)]
    pub max_sessions: usize,
    #[arg(long, env = "PORTFOLIO_MAX_CONNECTIONS", default_value_t = 32)]
    pub max_connections: usize,
    #[arg(long, env = "PORTFOLIO_SESSION_SECONDS", default_value_t = 600)]
    pub session_seconds: u64,
    #[arg(long, env = "PORTFOLIO_SETUP_SECONDS", default_value_t = 15)]
    pub setup_seconds: u64,
    /// Generate an Ed25519 key only if the specified key file does not exist.
    #[arg(long)]
    pub generate_host_key: bool,
    /// Probe a local SSH handshake and completed TUI frame, then exit.
    #[arg(long)]
    pub check: bool,
}

impl Config {
    pub fn validate(&self) -> anyhow::Result<()> {
        ensure!(
            (1..=64).contains(&self.max_sessions),
            "max-sessions must be 1..64"
        );
        ensure!(
            (1..=128).contains(&self.max_connections) && self.max_connections >= self.max_sessions,
            "max-connections must be max-sessions..128"
        );
        ensure!(
            (1..=86400).contains(&self.session_seconds),
            "session-seconds must be 1..86400"
        );
        ensure!(
            (1..=60).contains(&self.setup_seconds),
            "setup-seconds must be 1..60"
        );
        Ok(())
    }
    pub fn address(&self) -> SocketAddr {
        SocketAddr::new(self.bind, self.port)
    }
    pub fn probe_address(&self) -> SocketAddr {
        let ip = if self.bind.is_unspecified() {
            if self.bind.is_ipv6() {
                IpAddr::V6(Ipv6Addr::LOCALHOST)
            } else {
                IpAddr::from([127, 0, 0, 1])
            }
        } else {
            self.bind
        };
        SocketAddr::new(ip, self.port)
    }
    pub fn binary(&self) -> anyhow::Result<PathBuf> {
        let path = match &self.binary {
            Some(path) => path.clone(),
            None => std::env::current_exe()?
                .parent()
                .context("server executable has no parent")?
                .join("portfolio"),
        };
        path.canonicalize()
            .with_context(|| format!("TUI executable missing: {}", path.display()))
    }
    pub fn session_duration(&self) -> Duration {
        Duration::from_secs(self.session_seconds)
    }
    pub fn setup_duration(&self) -> Duration {
        Duration::from_secs(self.setup_seconds)
    }
    pub fn load_key(&self) -> anyhow::Result<PrivateKey> {
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        if !self.host_key.exists() && self.generate_host_key && !self.check {
            let key = PrivateKey::random(&mut rand::rng(), Algorithm::Ed25519)?;
            let encoded = key.to_openssh(russh::keys::ssh_key::LineEnding::LF)?;
            let mut file = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(&self.host_key)?;
            file.write_all(encoded.as_bytes())?;
            file.sync_all()?;
        }
        let permissions = fs::metadata(&self.host_key)
            .with_context(|| format!("host key missing: {}", self.host_key.display()))?
            .permissions();
        ensure!(
            permissions.mode() & 0o077 == 0,
            "host key must be private (chmod 600 {})",
            self.host_key.display()
        );
        russh::keys::load_secret_key(&self.host_key, None).context("load SSH host key")
    }
}

pub(crate) fn valid_route(route: &str) -> bool {
    !route.is_empty()
        && route.len() <= 512
        && !route.starts_with('-')
        && route
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"/-_".contains(&c))
}

pub(crate) fn terminal_size(cols: u32, rows: u32) -> portable_pty::PtySize {
    portable_pty::PtySize {
        cols: cols.clamp(1, 1000) as u16,
        rows: rows.clamp(1, 400) as u16,
        pixel_width: 0,
        pixel_height: 0,
    }
}

pub(crate) fn terminal_name(name: &str) -> &str {
    if !name.is_empty()
        && name.len() <= 64
        && name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"-+_.".contains(&c))
    {
        name
    } else {
        "xterm-256color"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn routes_cannot_be_options_or_commands() {
        for path in [
            "/",
            "/projects",
            "/blog/a-post",
            "about",
            "/blog/category/rust",
        ] {
            assert!(valid_route(path));
        }
        for path in [
            "",
            "--motion",
            "$(id)",
            "/blog;touch /tmp/x",
            "/about\n",
            "/a b",
            "/a\0b",
        ] {
            assert!(!valid_route(path));
        }
        assert!(!valid_route(&"a".repeat(513)));
    }
    #[test]
    fn remote_terminal_sizes_and_names_are_bounded() {
        let size = terminal_size(u32::MAX, 0);
        assert_eq!((size.cols, size.rows), (1000, 1));
        assert_eq!(terminal_name("xterm-kitty"), "xterm-kitty");
        assert_eq!(terminal_name("xterm\x1b[31m"), "xterm-256color");
    }
}
