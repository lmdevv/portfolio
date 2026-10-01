use super::{
    canvas::{Canvas, Glyph},
    images::Images,
    theme::*,
};
use crate::options::ImageMode;
use pulldown_cmark::{Event as MdEvent, Options, Parser, Tag, TagEnd};
use ratatui::{
    layout::Rect,
    style::{Modifier, Style},
};
use serde_json::Value;

pub(crate) fn markdown(
    c: &mut Canvas,
    article: &Value,
    images: &Images,
    mode: ImageMode,
    w: usize,
    start: usize,
) -> usize {
    let mut y = start;
    let mut pending: Vec<Glyph> = vec![];
    let mut stack: Vec<(Style, Option<String>)> = vec![(style(TEXT, false), None)];
    let mut lists: Vec<Option<u64>> = vec![];
    let mut quote = 0;
    let mut code = false;
    let mut image_tag: Option<(String, String)> = None;
    let mut table = false;
    let mut table_cell = false;
    let mut table_row = false;
    let flush = |c: &mut Canvas, pending: &mut Vec<Glyph>, y: &mut usize, quote: usize| {
        if !pending.is_empty() {
            let left = if quote > 0 { 2 } else { 0 };
            let rows = c.rich(left, *y, w.saturating_sub(left), pending);
            if quote > 0 {
                for yy in *y..*y + rows {
                    c.put(
                        0,
                        yy,
                        "│",
                        style(0xe4e4e7, false).add_modifier(Modifier::ITALIC),
                    );
                }
            }
            *y += rows;
            pending.clear();
        }
    };
    for event in Parser::new_ext(text_field(article, "body"), Options::all()) {
        match event {
            MdEvent::Start(tag) => match tag {
                Tag::Strong => {
                    let (st, link) = stack.last().unwrap().clone();
                    stack.push((st.fg(rgb(0xe4e4e7)).add_modifier(Modifier::BOLD), link));
                }
                Tag::Emphasis => {
                    let (st, link) = stack.last().unwrap().clone();
                    stack.push((st.add_modifier(Modifier::ITALIC), link));
                }
                Tag::Strikethrough => {
                    let (st, link) = stack.last().unwrap().clone();
                    stack.push((st.fg(rgb(SUBTLE)).add_modifier(Modifier::CROSSED_OUT), link));
                }
                Tag::Link { dest_url, .. } => {
                    let (st, _) = stack.last().unwrap().clone();
                    stack.push((
                        st.fg(rgb(0xe4e4e7)).add_modifier(Modifier::UNDERLINED),
                        Some(dest_url.to_string()),
                    ));
                }
                Tag::Heading { level, .. } => {
                    flush(c, &mut pending, &mut y, quote);
                    let st = style(
                        if level == pulldown_cmark::HeadingLevel::H1 {
                            BRIGHT
                        } else {
                            STRONG
                        },
                        true,
                    );
                    stack.push((
                        if level == pulldown_cmark::HeadingLevel::H1 {
                            st.add_modifier(Modifier::UNDERLINED)
                        } else {
                            st
                        },
                        None,
                    ));
                }
                Tag::List(n) => {
                    flush(c, &mut pending, &mut y, quote);
                    lists.push(n)
                }
                Tag::Item => {
                    flush(c, &mut pending, &mut y, quote);
                    let prefix = if let Some(Some(n)) = lists.last_mut() {
                        let v = format!("{n}. ");
                        *n += 1;
                        v
                    } else {
                        "• ".into()
                    };
                    let indent = "  ".repeat(lists.len().saturating_sub(1));
                    pending.extend(
                        format!("{indent}{prefix}")
                            .chars()
                            .map(|ch| Glyph::new(ch, style(SUBTLE, false))),
                    );
                }
                Tag::BlockQuote(_) => {
                    flush(c, &mut pending, &mut y, quote);
                    quote += 1;
                    stack.push((style(0xe4e4e7, false).add_modifier(Modifier::ITALIC), None));
                }
                Tag::CodeBlock(_) => {
                    flush(c, &mut pending, &mut y, quote);
                    code = true
                }
                Tag::Image { dest_url, .. } => {
                    flush(c, &mut pending, &mut y, quote);
                    image_tag = Some((dest_url.to_string(), String::new()));
                }
                Tag::Table(_) => {
                    flush(c, &mut pending, &mut y, quote);
                    table = true
                }
                Tag::TableHead | Tag::TableRow => {
                    table_row = true;
                    pending.extend("│ ".chars().map(|ch| Glyph::new(ch, style(FAINT, false))));
                }
                Tag::TableCell => table_cell = true,
                _ => {}
            },
            MdEvent::End(tag) => match tag {
                TagEnd::Strong | TagEnd::Emphasis | TagEnd::Strikethrough | TagEnd::Link
                    if stack.len() > 1 =>
                {
                    stack.pop();
                }
                TagEnd::Heading(_) => {
                    flush(c, &mut pending, &mut y, quote);
                    stack.pop();
                    y += 1
                }
                TagEnd::Paragraph => {
                    flush(c, &mut pending, &mut y, quote);
                    if lists.is_empty() {
                        y += 1
                    }
                }
                TagEnd::List(_) => {
                    flush(c, &mut pending, &mut y, quote);
                    lists.pop();
                    if lists.is_empty() {
                        y += 1
                    }
                }
                TagEnd::Item => flush(c, &mut pending, &mut y, quote),
                TagEnd::BlockQuote(_) => {
                    flush(c, &mut pending, &mut y, quote);
                    quote = quote.saturating_sub(1);
                    stack.pop();
                    y += 1
                }
                TagEnd::CodeBlock => {
                    code = false;
                    y += 1
                }
                TagEnd::Image => {
                    if let Some((src, alt)) = image_tag.take() {
                        let id = text_field(&article["images"], &src);
                        let iw = w.min(90);
                        let ih = images
                            .sources
                            .get(id)
                            .map(|i| {
                                ((iw as f64 / i.width() as f64 * i.height() as f64 / 2.).round()
                                    as usize)
                                    .clamp(1, 28)
                            })
                            .unwrap_or(iw / 2);
                        y += images.picture(
                            c,
                            id,
                            &alt,
                            Rect::new(0, y as u16, iw as u16, ih as u16),
                            mode,
                            false,
                        );
                        if !alt.is_empty()
                            && mode != ImageMode::Alt
                            && images.sources.contains_key(id)
                        {
                            y += c.paragraph(
                                0,
                                y,
                                iw,
                                &alt,
                                style(SUBTLE, false).add_modifier(Modifier::ITALIC),
                            );
                        }
                        y += 1;
                    }
                }
                TagEnd::TableCell => {
                    table_cell = false;
                    pending.extend(" │ ".chars().map(|ch| Glyph::new(ch, style(FAINT, false))));
                }
                TagEnd::TableHead | TagEnd::TableRow => {
                    table_row = false;
                    flush(c, &mut pending, &mut y, quote)
                }
                TagEnd::Table => {
                    table = false;
                    y += 1
                }
                _ => {}
            },
            MdEvent::Text(text) => {
                if let Some((_, alt)) = &mut image_tag {
                    alt.push_str(&text)
                } else if code {
                    for line in sanitize_text(&text).split_terminator('\n') {
                        c.text(0, y, line, style(0xe4e4e7, false).bg(rgb(SURFACE)));
                        y += 1;
                    }
                } else {
                    let (st, link) = stack.last().unwrap();
                    pending.extend(sanitize_text(&text).chars().map(|ch| Glyph {
                        c: ch,
                        st: *st,
                        link: link.clone(),
                    }));
                }
            }
            MdEvent::Code(text) => {
                let (st, link) = stack.last().unwrap();
                pending.extend(sanitize_text(&text).chars().map(|ch| Glyph {
                    c: ch,
                    st: st.fg(rgb(0xe4e4e7)).bg(rgb(SURFACE)),
                    link: link.clone(),
                }));
            }
            MdEvent::SoftBreak => pending.push(Glyph::new(' ', stack.last().unwrap().0)),
            MdEvent::HardBreak => flush(c, &mut pending, &mut y, quote),
            MdEvent::Rule => {
                flush(c, &mut pending, &mut y, quote);
                c.rule(0, y, w, "─", FAINT);
                y += 2;
            }
            MdEvent::TaskListMarker(done) => pending.extend(
                if done { "[x] " } else { "[ ] " }
                    .chars()
                    .map(|ch| Glyph::new(ch, style(MUTED, false))),
            ),
            MdEvent::Html(text) | MdEvent::InlineHtml(text) => pending.extend(
                sanitize_text(&text)
                    .chars()
                    .map(|ch| Glyph::new(ch, style(SUBTLE, false))),
            ),
            MdEvent::FootnoteReference(text) => pending.extend(
                format!("[{text}]")
                    .chars()
                    .map(|ch| Glyph::new(ch, style(SUBTLE, false))),
            ),
            _ => {}
        }
    }
    let _ = (table, table_cell, table_row);
    flush(c, &mut pending, &mut y, quote);
    y
}
