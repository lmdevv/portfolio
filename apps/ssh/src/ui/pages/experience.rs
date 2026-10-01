use crate::ui::canvas::Canvas;
use crate::ui::canvas::wrap;
use crate::ui::theme::*;
use serde_json::Value;

pub(crate) fn experience_page(c: &mut Canvas, a: &Value) {
    let wide = c.w >= 80;
    let mut y = 0;
    for (index, e) in items(&a["experiences"]).iter().enumerate() {
        let top = y;
        let inner = c.w.saturating_sub(3).max(1);
        c.text(3, y, text_field(e, "position"), style(BRIGHT, true));
        c.text(3, y + 1, text_field(e, "company"), style(MUTED, false));
        if wide {
            for (dy, key) in ["period", "location"].iter().enumerate() {
                let label = text_field(e, key);
                c.text(
                    c.w.saturating_sub(text_width(label)),
                    y + dy,
                    label,
                    style(SUBTLE, false),
                );
            }
            y += 2;
        } else {
            c.text(3, y + 2, text_field(e, "period"), style(SUBTLE, false));
            c.paragraph(
                3,
                y + 3,
                inner,
                text_field(e, "location"),
                style(SUBTLE, false),
            );
            y += 3 + wrap(text_field(e, "location"), inner).len();
        }
        y += 1;
        y += c.paragraph(
            3,
            y,
            inner,
            text_field(e, "description"),
            style(MUTED, false),
        );
        y += 1;
        for responsibility in items(&e["responsibilities"]) {
            c.text(3, y, "•", style(FAINT, false));
            y += c.paragraph(
                5,
                y,
                inner.saturating_sub(2),
                as_str(responsibility),
                style(MUTED, false),
            );
        }
        y += 1;
        y += c.pills(3, y, inner, items(&e["technologies"]));
        for yy in top..y {
            c.put(
                0,
                yy,
                "│",
                style(if index == 0 { MUTED } else { FAINT }, false),
            );
        }
        y += 2;
    }
    c.ensure(y.saturating_sub(1));
}
