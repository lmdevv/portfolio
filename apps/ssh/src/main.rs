mod content;
mod options;
mod ui;

use anyhow::{Context, ensure};
use clap::Parser;
use ratatui_image::picker::Picker;

fn main() {
    if let Err(error) = run() {
        eprintln!("portfolio: {error:#}");
        std::process::exit(1);
    }
}

fn run() -> anyhow::Result<()> {
    let options = options::Options::parse();
    if options.licenses {
        print!(
            "ASCII lettering adapted from OpenTUI.\n\n{}",
            include_str!("../assets/OpenTUI-LICENSE.txt")
        );
        return Ok(());
    }
    let content = content::load(options.content.as_deref())?;
    let path = options
        .path
        .or_else(|| std::env::var("SSH_ORIGINAL_COMMAND").ok())
        .unwrap_or_default();
    let route = ui::parse_route(&path, &content);
    let motion =
        options.snapshot.is_none() && options::motion_enabled(options.motion, options.no_motion);
    let images = ui::Images::new(&content, Picker::halfblocks());
    let app = ui::App::new(content, route, images, motion, options.images);
    if let Some(size) = options.snapshot {
        let (width, height) = (usize::from(size[0]), usize::from(size[1]));
        ensure!(
            (1..=1000).contains(&width) && (1..=400).contains(&height),
            "snapshot dimensions must be 1..1000 × 1..400"
        );
        println!("{}", ui::snapshot(app, width, height));
        return Ok(());
    }
    ui::run(app).context("terminal session failed")
}
