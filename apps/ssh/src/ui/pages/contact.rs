use super::contact_links;
use crate::ui::app::Action;
use crate::ui::canvas::Canvas;
use crate::ui::canvas::Glyph;
use crate::ui::theme::*;
use serde_json::Value;

pub(crate) fn contact_page(c: &mut Canvas, a: &Value, selected: usize) -> Option<(usize, usize)> {
    let mut y = c.paragraph(
        0,
        0,
        c.w.min(70),
        text_field(&a["contact"], "intro"),
        style(MUTED, false),
    ) + 2;
    let mut selected_rect = None;
    for (i, link) in contact_links(a).iter().enumerate() {
        let selected = i == selected;
        let glyph = match text_field(link, "kind") {
            "email" => "@ ",
            "github" => "gh",
            "linkedin" => "in",
            _ => "x ",
        };
        let label = text_field(link, "label");
        let href = text_field(link, "href");
        let mut glyphs = vec![];
        let prefix = if selected { "› " } else { "  " };
        for ch in prefix.chars() {
            glyphs.push(Glyph::new(
                ch,
                style(if selected { BRIGHT } else { SUBTLE }, selected),
            ))
        }
        for ch in format!("{glyph} ").chars() {
            glyphs.push(Glyph::new(ch, style(MUTED, selected)))
        }
        for ch in label.chars() {
            glyphs.push(Glyph {
                c: ch,
                st: style(if selected { BRIGHT } else { SUBTLE }, selected),
                link: Some(href.into()),
            })
        }
        for ch in " ↗".chars() {
            glyphs.push(Glyph::new(ch, style(FAINT, selected)))
        }
        if selected {
            for ch in format!("   {} · enter to copy", display_url(href)).chars() {
                glyphs.push(Glyph::new(ch, style(FAINT, true)))
            }
        }
        let height = c.rich(0, y, c.w, &glyphs);
        c.hit(0, y, c.w, height, Action::Contact(i));
        if selected {
            selected_rect = Some((y, height))
        }
        y += height
            + if text_field(link, "kind") == "email" {
                2
            } else {
                1
            };
    }
    y += 2;
    c.text(
        0,
        y,
        text_field(&a["profile"]["location"], "city"),
        style(SUBTLE, false),
    );
    c.text(
        0,
        y + 1,
        text_field(&a["profile"]["location"], "country"),
        style(SUBTLE, false),
    );
    selected_rect
}
