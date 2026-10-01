use clap::{Parser, ValueEnum};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub(crate) enum ImageMode {
    Auto,
    Blocks,
    Ascii,
    Alt,
}

impl ImageMode {
    pub(crate) fn next(self) -> Self {
        match self {
            Self::Auto => Self::Blocks,
            Self::Blocks => Self::Ascii,
            Self::Ascii => Self::Alt,
            Self::Alt => Self::Auto,
        }
    }
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Blocks => "blocks",
            Self::Ascii => "ascii",
            Self::Alt => "alt",
        }
    }
}

#[derive(Parser)]
#[command(
    name = "portfolio",
    version,
    about = "Luis Mario Agreda's portfolio, in your terminal",
    after_help = "Keys: 1–6 pages · tab · arrows/j/k/h/l · enter · esc · ? help · m motion · i images · y copy · q quit"
)]
pub(crate) struct Options {
    /// Page URL or article slug, e.g. /projects or /blog/my-post.
    pub path: Option<String>,
    #[arg(long, value_enum, default_value = "auto", env = "PORTFOLIO_IMAGES")]
    pub images: ImageMode,
    /// Animate backgrounds (off by default over SSH).
    #[arg(long, conflicts_with = "no_motion")]
    pub motion: bool,
    #[arg(long)]
    pub no_motion: bool,
    /// Override embedded content with a local JSON snapshot.
    #[arg(long)]
    pub content: Option<PathBuf>,
    /// Render terminal cells as JSON without an interactive terminal.
    #[arg(long, num_args = 2, value_names = ["WIDTH", "HEIGHT"])]
    pub snapshot: Option<Vec<u16>>,
    /// Print the license for the embedded ASCII font data.
    #[arg(long)]
    pub licenses: bool,
}

pub(crate) fn motion_enabled(enabled: bool, disabled: bool) -> bool {
    if disabled {
        return false;
    }
    if enabled {
        return true;
    }
    if let Ok(value) = std::env::var("PORTFOLIO_MOTION") {
        return value != "0";
    }
    !["SSH_CONNECTION", "SSH_CLIENT", "SSH_TTY"]
        .iter()
        .any(|key| std::env::var_os(key).is_some())
}
