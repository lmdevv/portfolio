use crate::ui::app::Action;
use crate::ui::canvas::Canvas;
use crate::ui::canvas::wrap;
use crate::ui::theme::*;
use serde_json::Value;

pub(crate) fn project_page(c: &mut Canvas, a: &Value, selected: usize) -> Option<(usize, usize)> {
    let cols = if c.w >= 110 { 2 } else { 1 };
    let cardw = c.w.saturating_sub((cols - 1) * 2) / cols;
    let inner = cardw.saturating_sub(3).max(1);
    let mut y = 0;
    let mut selected_rect = None;
    for (row_index, row) in items(&a["projects"]).chunks(cols).enumerate() {
        let metrics: Vec<_> = row
            .iter()
            .map(|p| {
                let desc = wrap(text_field(p, "description"), inner);
                let topics = items(&p["topics"])
                    .iter()
                    .map(|s| format!("#{}", s.as_str().unwrap_or("")))
                    .collect::<Vec<_>>()
                    .join("  ");
                let topics = wrap(&topics, inner);
                let mut tmp = Canvas::new(cardw);
                let pills = tmp.pills(2, 0, inner, items(&p["languages"]));
                (desc, topics, pills)
            })
            .collect();
        let height = metrics
            .iter()
            .map(|(d, t, p)| 7 + d.len() + t.len() + p)
            .max()
            .unwrap_or(2);
        for (col, p) in row.iter().enumerate() {
            let index = row_index * cols + col;
            let x = col * (cardw + 2);
            let (desc, topics, pills) = &metrics[col];
            c.bordered_box(
                x,
                y,
                cardw,
                height,
                if index == selected { SUBTLE } else { SURFACE },
                None,
            );
            c.hit(x, y, cardw, height, Action::Project(index));
            let title = format!(
                "{}{}",
                if index == selected { "› " } else { "" },
                text_field(p, "title")
            );
            c.text(
                x + 2,
                y + 1,
                &title,
                style(if index == selected { BRIGHT } else { STRONG }, true),
            );
            if let Some(link) = p["homepage"].as_object() {
                let glyph = match link.get("kind").map(as_str).unwrap_or("") {
                    "web" => "◎",
                    "github" => "◆",
                    _ => "▣",
                };
                let label = format!("{glyph} {}", link.get("label").map(as_str).unwrap_or(""));
                let lx = x + cardw.saturating_sub(text_width(&label) + 2);
                c.link(
                    lx,
                    y + 1,
                    &label,
                    link.get("url").map(as_str).unwrap_or(""),
                    style(SUBTLE, false),
                );
            }
            for (i, line) in desc.iter().enumerate() {
                c.text(x + 2, y + 3 + i, line, style(MUTED, false));
            }
            // Yoga distributes spare rows among auto-sized children in a stretched card.
            let natural = 7 + desc.len() + topics.len() + pills;
            let extra = height.saturating_sub(natural);
            let yy = y + 4 + desc.len() + extra / 2;
            c.pills(x + 2, yy, inner, items(&p["languages"]));
            for (i, line) in topics.iter().enumerate() {
                c.text(x + 2, yy + pills + 1 + i, line, style(SUBTLE, false));
            }
            let url = text_field(p, "url");
            c.link(
                x + 2,
                yy + pills + 1 + topics.len(),
                &format!("↗ {}", display_url(url)),
                url,
                style(FAINT, false),
            );
            if index == selected {
                selected_rect = Some((y, height));
            }
        }
        y += height + 1;
    }
    c.ensure(y.saturating_sub(1));
    selected_rect
}
