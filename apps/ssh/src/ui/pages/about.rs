use crate::options::ImageMode;
use crate::ui::canvas::Canvas;
use crate::ui::canvas::Glyph;
use crate::ui::images::Images;
use crate::ui::theme::*;
use ratatui::layout::Rect;
use serde_json::Value;

pub(crate) fn about_page(c: &mut Canvas, a: &Value, images: &Images, mode: ImageMode) {
    let stacked = c.w < 72;
    let pw = if stacked {
        28.min(c.w)
    } else {
        32.min(c.w * 3 / 10)
    };
    let ph = (pw as f64 / 2.).round() as usize;
    let used = images.picture(
        c,
        "photo",
        text_field(&a["profile"]["photo"], "alt"),
        Rect::new(0, 0, pw as u16, ph as u16),
        mode,
        true,
    );
    let x = if stacked { 0 } else { pw + 4 };
    let mut y = if stacked { used + 1 } else { 0 };
    let maxw = c.w.saturating_sub(x).clamp(1, 80);
    for paragraph in items(&a["profile"]["bio"]) {
        let mut glyphs = vec![];
        for segment in items(paragraph) {
            let (text, bold) = if segment.is_string() {
                (as_str(segment), false)
            } else {
                (text_field(segment, "strong"), true)
            };
            glyphs.extend(
                sanitize_text(text)
                    .chars()
                    .map(|ch| Glyph::new(ch, style(if bold { STRONG } else { MUTED }, bold))),
            );
        }
        y += c.rich(x, y, maxw, &glyphs) + 1;
    }
    c.ensure(y.max(used).saturating_sub(1));
}
