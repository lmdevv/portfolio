use crate::options::ImageMode;
use crate::ui::app::Action;
use crate::ui::canvas::Canvas;
use crate::ui::routes::numbered;
use crate::ui::theme::*;
use ratatui::style::Style;

pub(crate) fn footer(c: &mut Canvas, w: usize, h: usize, active: usize, toast: Option<&str>) {
    c.fill(0, h - 1, w, 1, Style::default().bg(rgb(BG)));
    let compact = w < 96;
    let mut x = 2;
    for (i, label) in ["⌂ /", "Projects", "Experience", "Blog", "About", "Contact"]
        .iter()
        .enumerate()
    {
        let v = if compact && i != active {
            format!("{}", i + 1)
        } else {
            format!("{} {label}", i + 1)
        };
        c.text(
            x,
            h - 1,
            &v,
            style(if i == active { STRONG } else { SUBTLE }, i == active),
        );
        c.put(
            x,
            h - 1,
            &(i + 1).to_string(),
            style(
                if compact && i == active {
                    STRONG
                } else {
                    FAINT
                },
                i == active,
            ),
        );
        c.hit(x, h - 1, text_width(&v), 1, Action::Navigate(numbered(i)));
        x += text_width(&v) + if compact { 2 } else { 3 };
    }
    let hint = toast.unwrap_or(if compact { "? help" } else { "? help  q quit" });
    let x = w.saturating_sub(text_width(hint) + 2);
    c.text(
        x,
        h - 1,
        hint,
        style(if toast.is_some() { STRONG } else { FAINT }, false),
    );
    c.hit(x, h - 1, text_width(hint), 1, Action::Help);
}

pub(crate) fn help(c: &mut Canvas, w: usize, h: usize, mode: ImageMode, motion: bool) {
    let bw = 66.min(w);
    let bh = 22.min(h);
    let x = (w - bw) / 2;
    let y = (h - bh) / 2;
    c.bordered_box(x, y, bw, bh, SUBTLE, None);
    let label = " keys ";
    c.text(x + (bw - label.len()) / 2, y, label, style(SUBTLE, false));
    let sections = [
        (
            "Navigate",
            vec![
                ("1-6", "jump to a page"),
                ("tab / shift+tab", "next / previous page"),
                ("esc / backspace", "go back"),
                ("enter", "open selection"),
            ],
        ),
        (
            "Move",
            vec![
                ("j k / ↑ ↓", "scroll or select"),
                ("h l / ← →", "switch buttons or categories"),
                ("space / pgdn", "page down"),
                ("g / G", "top / bottom"),
            ],
        ),
        (
            "Extras",
            vec![
                ("y", "copy link (OSC 52)"),
                ("i", "cycle images: auto, blocks, ascii, alt"),
                ("m", "toggle motion"),
                ("q / ctrl+c", "quit"),
            ],
        ),
    ];
    let mut yy = y + 2;
    for (title, keys) in sections {
        if yy >= y + bh - 1 {
            break;
        }
        c.text(x + 4, yy, title, style(STRONG, true));
        yy += 1;
        for (key, desc) in keys {
            if yy >= y + bh - 1 {
                break;
            }
            c.text(x + 4, yy, key, style(BRIGHT, false));
            c.text(x + 22, yy, desc, style(MUTED, false));
            yy += 1;
        }
        yy += 1;
    }
    if yy < y + bh - 1 {
        c.text(
            x + 4,
            yy,
            &format!(
                "images: {} · motion: {} · esc to close",
                mode.as_str(),
                if motion { "on" } else { "off" }
            ),
            style(SUBTLE, false),
        );
    }
}
