use super::{
    canvas::{Canvas, Glyph},
    theme::{MUTED, STRONG, SUBTLE, SURFACE, rgb, sanitize_text},
};
use ratatui::style::{Modifier, Style};
use std::{collections::HashMap, sync::LazyLock};
use syntect::{
    easy::HighlightLines,
    highlighting::{Color, FontStyle, StyleModifier, Theme, ThemeItem},
    parsing::SyntaxSet,
    util::LinesWithEndings,
};

const CODE_TEXT: u32 = 0xe4e4e7;
static SYNTAXES: LazyLock<SyntaxSet> = LazyLock::new(SyntaxSet::load_defaults_newlines);
static THEME: LazyLock<Theme> = LazyLock::new(|| {
    let mut theme = Theme::default();
    theme.settings.foreground = Some(color(CODE_TEXT));
    theme.scopes = [
        ("keyword, storage", STRONG, FontStyle::BOLD),
        ("string", MUTED, FontStyle::empty()),
        ("comment", SUBTLE, FontStyle::ITALIC),
        ("constant.numeric", CODE_TEXT, FontStyle::empty()),
        ("entity.name.function", STRONG, FontStyle::empty()),
        (
            "entity.name.type, support.type",
            CODE_TEXT,
            FontStyle::ITALIC,
        ),
        ("punctuation", SUBTLE, FontStyle::empty()),
    ]
    .into_iter()
    .map(|(scope, foreground, font_style)| ThemeItem {
        scope: scope.parse().expect("valid syntax scope"),
        style: StyleModifier {
            foreground: Some(color(foreground)),
            background: None,
            font_style: Some(font_style),
        },
    })
    .collect();
    theme
});

fn color(rgb: u32) -> Color {
    Color {
        r: (rgb >> 16) as u8,
        g: (rgb >> 8) as u8,
        b: rgb as u8,
        a: 255,
    }
}

#[derive(Default)]
pub(crate) struct CodeBlocks(HashMap<(String, String), Vec<Vec<Glyph>>>);

impl CodeBlocks {
    pub(crate) fn clear(&mut self) {
        self.0.clear();
    }

    pub(crate) fn draw(
        &mut self,
        canvas: &mut Canvas,
        mut y: usize,
        width: usize,
        block: (String, String),
    ) -> usize {
        let lines = self
            .0
            .entry(block)
            .or_insert_with_key(|(language, source)| highlight(language, source));
        for line in lines {
            y += canvas.rich(0, y, width, line);
        }
        y
    }
}

fn highlight(language: &str, code: &str) -> Vec<Vec<Glyph>> {
    let mut highlighter = if language.is_empty() {
        None
    } else {
        SYNTAXES
            .find_syntax_by_token(language)
            .map(|syntax| HighlightLines::new(syntax, &THEME))
    };
    let fallback = Style::default().fg(rgb(CODE_TEXT)).bg(rgb(SURFACE));
    LinesWithEndings::from(code)
        .map(|line| {
            let Some(tokens) = highlighter
                .as_mut()
                .and_then(|highlighter| highlighter.highlight_line(line, &SYNTAXES).ok())
            else {
                return sanitize_text(line.trim_end_matches('\n'))
                    .chars()
                    .map(|c| Glyph::new(c, fallback))
                    .collect();
            };
            let mut glyphs = Vec::new();
            for (token, text) in tokens {
                let Color { r, g, b, .. } = token.foreground;
                let mut style = fallback.fg(ratatui::style::Color::Rgb(r, g, b));
                if token.font_style.contains(FontStyle::BOLD) {
                    style = style.add_modifier(Modifier::BOLD);
                }
                if token.font_style.contains(FontStyle::ITALIC) {
                    style = style.add_modifier(Modifier::ITALIC);
                }
                glyphs.extend(
                    sanitize_text(text.trim_end_matches('\n'))
                        .chars()
                        .map(|c| Glyph::new(c, style)),
                );
            }
            glyphs
        })
        .collect()
}
