use ratatui::style::{Color, Modifier, Style};
use serde_json::Value;
use unicode_width::UnicodeWidthChar;

pub(crate) const BG: u32 = 0x18181b;
pub(crate) const TEXT: u32 = 0xd4d4d8;
pub(crate) const MUTED: u32 = 0xa1a1aa;
pub(crate) const SUBTLE: u32 = 0x71717a;
pub(crate) const FAINT: u32 = 0x52525b;
pub(crate) const BRIGHT: u32 = 0xfafafa;
pub(crate) const STRONG: u32 = 0xf4f4f5;
pub(crate) const SURFACE: u32 = 0x27272a;
pub(crate) fn rgb(n: u32) -> Color {
    Color::Rgb((n >> 16) as u8, (n >> 8) as u8, n as u8)
}
pub(crate) fn style(fg: u32, bold: bool) -> Style {
    Style::default().fg(rgb(fg)).add_modifier(if bold {
        Modifier::BOLD
    } else {
        Modifier::empty()
    })
}
pub(crate) fn as_str(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}
pub(crate) fn text_field<'a>(v: &'a Value, key: &str) -> &'a str {
    as_str(&v[key])
}
pub(crate) fn items(v: &Value) -> &[Value] {
    v.as_array().map(|a| a.as_slice()).unwrap_or(&[])
}
pub(crate) fn sanitize_text(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_control() || *c == '\n' || *c == '\t')
        .collect::<String>()
        .replace('\t', "    ")
}
pub(crate) fn text_width(s: &str) -> usize {
    s.chars().map(|c| c.width().unwrap_or(0)).sum()
}
pub(crate) fn display_url(url: &str) -> String {
    url.trim_start_matches("mailto:")
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .trim_start_matches("www.")
        .trim_end_matches('/')
        .into()
}
pub(crate) fn valid_url(url: &str) -> bool {
    !url.chars().any(char::is_control)
        && ["https://", "http://", "mailto:"]
            .iter()
            .any(|p| url.starts_with(p))
}
