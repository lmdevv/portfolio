use super::article_meta;
use crate::options::ImageMode;
use crate::ui::app::Action;
use crate::ui::canvas::Canvas;
use crate::ui::code::CodeBlocks;
use crate::ui::images::Images;
use crate::ui::markdown::markdown;
use crate::ui::routes::Route;
use crate::ui::theme::*;
use ratatui::style::Modifier;
use serde_json::Value;

pub(crate) fn article_page(
    c: &mut Canvas,
    a: &Value,
    index: usize,
    images: &Images,
    mode: ImageMode,
    code_blocks: &mut CodeBlocks,
) {
    let article = &a["articles"][index];
    let w = c.w.min(88);
    c.text(
        0,
        0,
        &format!(" {} ", text_field(article, "category")),
        style(MUTED, false).bg(rgb(SURFACE)),
    );
    let mut y = 2;
    y += c.paragraph(0, y, w, text_field(article, "title"), style(BRIGHT, true));
    y += c.paragraph(0, y, w, &article_meta(article, true), style(SUBTLE, false));
    y += 1;
    c.rule(0, y, w, "─", FAINT);
    y += 2;
    y = markdown(c, article, images, mode, w, y, code_blocks);
    let related: Vec<_> = items(&a["articles"])
        .iter()
        .enumerate()
        .filter(|(i, v)| {
            *i != index && text_field(v, "category") == text_field(article, "category")
        })
        .collect();
    if !related.is_empty() {
        y += 2;
        c.rule(0, y, w, "─", FAINT);
        y += 2;
        c.text(0, y, "Related Articles", style(MUTED, true));
        y += 2;
        for (i, other) in related {
            let top = y;
            y += c.paragraph(
                0,
                y,
                w,
                text_field(other, "title"),
                style(BRIGHT, false).add_modifier(Modifier::UNDERLINED),
            );
            c.hit(0, top, w, y - top, Action::Navigate(Route::Article(i)));
            y += c.paragraph(
                0,
                y,
                w,
                &format!(
                    "{} · {}",
                    text_field(other, "pubDate"),
                    text_field(other, "author")
                ),
                style(SUBTLE, false),
            );
            y += 1;
        }
    }
    y += 1;
    c.paragraph(
        0,
        y,
        w,
        "esc back to the blog · j/k scroll · i image mode",
        style(FAINT, false),
    );
}
