use super::article_meta;
use crate::ui::app::Action;
use crate::ui::canvas::Canvas;
use crate::ui::theme::*;
use serde_json::Value;

pub(crate) fn blog_page(
    c: &mut Canvas,
    a: &Value,
    visible: &[usize],
    selected: usize,
) -> Option<(usize, usize)> {
    if visible.is_empty() {
        let art = "  ┌────────────────────┐\n  │ ▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔   │\n  │ ▔▔▔▔▔▔▔▔▔▔▔        │\n  │ ▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔    │\n  │ ▔▔▔▔▔▔▔ ▌          │\n  └────────────────────┘";
        for (y, line) in art.lines().enumerate() {
            c.text(0, y + 1, line, style(FAINT, false));
        }
        c.paragraph(
            0,
            8,
            c.w,
            "Nothing published yet. Posts are on the way.",
            style(MUTED, false),
        );
        return None;
    }
    let mut y = 0;
    let mut selected_rect = None;
    for (pos, index) in visible.iter().enumerate() {
        let article = &a["articles"][*index];
        let top = y;
        let active = pos == selected;
        y += c.paragraph(
            2,
            y,
            c.w.saturating_sub(2),
            text_field(article, "title"),
            style(if active { BRIGHT } else { TEXT }, true),
        );
        if !text_field(article, "snippet").is_empty() {
            y += c.paragraph(
                2,
                y,
                c.w.saturating_sub(2),
                text_field(article, "snippet"),
                style(MUTED, false),
            );
        }
        y += c.paragraph(
            2,
            y,
            c.w.saturating_sub(2),
            &article_meta(article, false),
            style(SUBTLE, false),
        );
        for yy in top..y {
            c.put(0, yy, "│", style(if active { MUTED } else { BG }, false));
        }
        c.hit(0, top, c.w, y - top, Action::Article(*index));
        if active {
            selected_rect = Some((top, y - top))
        }
        y += 1;
    }
    c.ensure(y.saturating_sub(1));
    selected_rect
}
