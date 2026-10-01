use crate::ui::app::Action;
use crate::ui::canvas::Canvas;
use crate::ui::routes::Route;
use crate::ui::theme::*;
use crate::ui::warp::warp;
use serde_json::Value;

pub(crate) fn hero(
    c: &mut Canvas,
    a: &Value,
    route: &Route,
    focus: usize,
    h: usize,
    t: f64,
    toast: Option<&str>,
) {
    let w = c.w;
    warp(c, 0, 0, w, h, t, true);
    let missing = matches!(route, Route::Missing(_));
    let f = if w >= 64 && h >= 30 { "block" } else { "tiny" };
    let mut y = 1;
    if missing {
        c.ascii(
            a,
            if w >= 32 && h >= 10 { "block" } else { "tiny" },
            3,
            y,
            "404",
            [BRIGHT, TEXT],
        );
    } else {
        for word in ["firstName", "middleName", "lastName"] {
            y += c.ascii(a, f, 3, y, text_field(&a["profile"], word), [BRIGHT, TEXT]);
        }
        c.text(
            3,
            y + 1,
            &format!(
                "{} · {}",
                text_field(&a["profile"], "role"),
                text_field(&a["profile"]["location"], "city")
            ),
            style(MUTED, false),
        );
    }
    let labels: Vec<&str> = if missing {
        vec!["Go Home", "View Projects"]
    } else {
        vec![
            "Let's Connect",
            "View Projects",
            "Experience",
            "Blog",
            "About",
        ]
    };
    let hint = toast.or(if missing {
        None
    } else {
        Some("←→ choose · enter · m motion · ? help")
    });
    let cw = w.saturating_sub(6).max(1);
    let mut positions = vec![];
    let mut xx = 0;
    let mut dy = 0;
    for label in &labels {
        let n = text_width(label) + 4;
        if xx > 0 && xx + n > cw {
            xx = 0;
            dy += 2
        }
        positions.push((xx, dy, n));
        xx += n + 1;
    }
    let rows = dy + 1;
    let hint_below = hint.is_some_and(|hint| {
        positions
            .last()
            .is_some_and(|p| p.0 + p.2 + text_width(hint) > cw)
    });
    let lower = rows + if hint_below { 2 } else { 0 };
    let top = h.saturating_sub(1 + lower + 2);
    if let Route::Missing(path) = route {
        c.text(3, top, path, style(STRONG, false));
        c.text(
            3 + text_width(path),
            top,
            " does not exist.",
            style(MUTED, false),
        );
    } else if a["profile"]["availableForWork"].as_bool().unwrap_or(false) {
        c.text(
            3,
            top,
            "●",
            style(
                if ((t / 0.8).floor() as usize).is_multiple_of(2) {
                    STRONG
                } else {
                    FAINT
                },
                false,
            ),
        );
        c.text(5, top, "Available For Work", style(TEXT, false));
    }
    let by = top + 2;
    for (i, (label, (x, dy, n))) in labels.iter().zip(positions).enumerate() {
        let bg = if i == 0 {
            Some(if focus == 0 { BRIGHT } else { TEXT })
        } else if i == focus {
            Some(0x3f3f46)
        } else {
            None
        };
        let mut st = style(
            if i == 0 {
                0x09090b
            } else if i == focus {
                BRIGHT
            } else {
                0xe4e4e7
            },
            i == focus,
        );
        if let Some(bg) = bg {
            st = st.bg(rgb(bg));
            c.text(3 + x, by + dy, &" ".repeat(n), st);
        }
        c.text(5 + x, by + dy, label, st);
        c.hit(3 + x, by + dy, n, 1, Action::HeroButton(i));
    }
    if let Some(hint) = hint {
        c.text(
            if hint_below {
                3
            } else {
                w.saturating_sub(3 + text_width(hint))
            },
            if hint_below {
                by + rows + 1
            } else {
                by + rows - 1
            },
            hint,
            style(if toast.is_some() { STRONG } else { SUBTLE }, false),
        );
    }
}
