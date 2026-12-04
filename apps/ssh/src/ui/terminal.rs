use super::{app::App, canvas::Link};
use crate::options::ImageMode;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event},
    execute,
    terminal::{self, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    Terminal,
    backend::CrosstermBackend,
    buffer::{Buffer, Cell},
    style::{Color, Modifier},
};
use ratatui_image::picker::{Picker, ProtocolType};
use serde_json::{Value, json};
use std::{
    io::{self, IsTerminal, Write},
    time::{Duration, Instant},
};

pub(crate) struct TerminalGuard;
impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = terminal::disable_raw_mode();
        let _ = execute!(
            io::stdout(),
            DisableMouseCapture,
            LeaveAlternateScreen,
            crossterm::cursor::Show
        );
        let _ = io::stdout().flush();
    }
}

fn image_picker() -> Picker {
    let forced = match std::env::var("OPENTUI_IMAGE_PROTOCOL").as_deref() {
        Ok("blocks") => return Picker::halfblocks(),
        Ok("kitty") => Some(ProtocolType::Kitty),
        Ok("sixel") => Some(ProtocolType::Sixel),
        _ => None,
    };
    if forced.is_none()
        && (std::env::var_os("TMUX").is_some()
            || std::env::var("TERM").is_ok_and(|term| term.starts_with("tmux"))
            || matches!(
                std::env::var("OPENTUI_GRAPHICS").as_deref(),
                Ok("false" | "0")
            ))
    {
        return Picker::halfblocks();
    }
    let mut picker = Picker::from_query_stdio().unwrap_or_else(|_| Picker::halfblocks());
    if let Some(protocol) = forced {
        picker.set_protocol_type(protocol);
    }
    picker
}
pub(crate) fn cell_sgr(st: &Cell) -> String {
    let mut codes = vec!["0".to_owned()];
    if st.modifier.contains(Modifier::BOLD) {
        codes.push("1".into())
    }
    if st.modifier.contains(Modifier::ITALIC) {
        codes.push("3".into())
    }
    if st.modifier.contains(Modifier::UNDERLINED) {
        codes.push("4".into())
    }
    if st.modifier.contains(Modifier::CROSSED_OUT) {
        codes.push("9".into())
    }
    if let Color::Rgb(r, g, b) = st.fg {
        codes.push(format!("38;2;{r};{g};{b}"))
    }
    if let Color::Rgb(r, g, b) = st.bg {
        codes.push(format!("48;2;{r};{g};{b}"))
    }
    format!("\x1b[{}m", codes.join(";"))
}
pub(crate) fn hyperlinks(links: &[Link], buffer: &Buffer, out: &mut impl Write) -> io::Result<()> {
    for link in links {
        let r = link.rect;
        if r.y >= buffer.area.height || r.x >= buffer.area.width {
            continue;
        }
        write!(
            out,
            "\x1b[{};{}H\x1b]8;;{}\x1b\\",
            r.y + 1,
            r.x + 1,
            link.url
        )?;
        for x in r.x..r.right().min(buffer.area.width) {
            let cell = &buffer[(x, r.y)];
            if cell.symbol().is_empty() {
                continue;
            }
            write!(out, "{}{}", cell_sgr(cell), cell.symbol())?;
        }
        write!(out, "\x1b]8;;\x1b\\\x1b[0m")?;
    }
    Ok(())
}
pub(crate) fn run(mut app: App) -> io::Result<()> {
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err(io::Error::other(
            "Run portfolio in an interactive terminal (or use --snapshot).",
        ));
    }
    terminal::enable_raw_mode()?;
    let _guard = TerminalGuard;
    execute!(
        io::stdout(),
        EnterAlternateScreen,
        EnableMouseCapture,
        crossterm::cursor::Hide
    )?;
    crossterm::style::force_color_output(true);
    let mut terminal = Terminal::new(CrosstermBackend::new(io::stdout()))?;
    let mut picker_initialized = false;
    let mut dirty = true;
    let mut last_frame = Instant::now() - Duration::from_secs(1);
    let mut old_view = None;
    loop {
        let now = Instant::now();
        let toast_expired = app
            .toast
            .as_ref()
            .is_some_and(|(_, deadline)| now >= *deadline);
        if dirty
            || toast_expired
            || app.motion && now.duration_since(last_frame) >= Duration::from_millis(250)
        {
            if app.image_mode == ImageMode::Auto && !picker_initialized {
                app.images.picker = image_picker();
                picker_initialized = true;
            }
            let size = terminal.size()?;
            let view = (
                app.route.clone(),
                app.scroll,
                app.image_mode,
                app.help,
                size.width,
                size.height,
            );
            if old_view.as_ref() != Some(&view) {
                terminal.clear()?;
                app.images.protocols.clear();
            }
            let buffer = app.frame(size.width as usize, size.height as usize);
            execute!(terminal.backend_mut(), terminal::BeginSynchronizedUpdate)?;
            terminal.draw(|f| {
                for y in 0..buffer.area.height {
                    for x in 0..buffer.area.width {
                        f.buffer_mut()[(x, y)] = buffer[(x, y)].clone();
                    }
                }
            })?;
            hyperlinks(&app.links, &buffer, terminal.backend_mut())?;
            execute!(
                terminal.backend_mut(),
                terminal::EndSynchronizedUpdate,
                crossterm::cursor::Hide
            )?;
            terminal.backend_mut().flush()?;
            old_view = Some((
                app.route.clone(),
                app.scroll,
                app.image_mode,
                app.help,
                size.width,
                size.height,
            ));
            dirty = false;
            last_frame = now;
        }
        let wait = if app.motion {
            Duration::from_millis(250).saturating_sub(last_frame.elapsed())
        } else if let Some((_, deadline)) = &app.toast {
            deadline
                .saturating_duration_since(Instant::now())
                .min(Duration::from_secs(1))
        } else {
            Duration::from_secs(1)
        };
        if event::poll(wait)? {
            let event = event::read()?;
            if let Event::Resize(_, _) = event {
                terminal.autoresize()?;
            }
            if app.event(event)? {
                break;
            }
            dirty = true;
        }
    }
    Ok(())
}
pub(crate) fn snapshot(mut app: App, w: usize, h: usize) -> Value {
    let buffer = app.frame(w, h);
    let color = |c: Color| match c {
        Color::Rgb(r, g, b) => format!("{r:02x}{g:02x}{b:02x}"),
        _ => "default".into(),
    };
    let cells:Vec<_>=buffer.content.iter().map(|c|json!({"s":c.symbol(),"fg":color(c.fg),"bg":color(c.bg),"bold":c.modifier.contains(Modifier::BOLD),"underscore":c.modifier.contains(Modifier::UNDERLINED),"italic":c.modifier.contains(Modifier::ITALIC)})).collect();
    json!({"width":buffer.area.width,"height":buffer.area.height,"cells":cells})
}
