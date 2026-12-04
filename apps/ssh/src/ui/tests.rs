use super::{App, parse_route, routes::Route, theme};
use crate::{content, options::ImageMode};
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::buffer::Buffer;
use serde_json::json;

fn app(path: &str) -> App {
    let mut content = content::load(None).unwrap();
    content["articles"] = json!([
        {"title":"Reader fixture", "slug":"reader", "category":"Rust", "pubDate":"January 1, 2025", "author":"Luis", "readingDuration":2,
         "body":"# Heading\n\n**Strong** and [a link](https://example.com).\n\n- List item\n\n> Quote\n\n```rust\nfn main() {}\n```\n\n![Portrait](portrait.jpg)\n", "images":{"portrait.jpg":"photo"}},
        {"title":"Related fixture", "slug":"related", "category":"Rust", "body":"Related text", "images":{}},
        {"title":"Other fixture", "slug":"other", "category":"Web", "body":"Other text", "images":{}}
    ]);
    let route = parse_route(path, &content);
    App::new(content, route, false, ImageMode::Blocks)
}

fn key(app: &mut App, code: KeyCode) -> bool {
    app.event(Event::Key(KeyEvent::new(code, KeyModifiers::NONE)))
        .unwrap()
}

fn text(buffer: &Buffer) -> String {
    buffer
        .content
        .chunks(usize::from(buffer.area.width))
        .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn all_pages_render_at_normal_and_minimal_terminal_sizes() {
    for path in [
        "/",
        "/projects",
        "/experience",
        "/blog",
        "/about",
        "/contact",
        "/blog/reader",
        "/missing",
    ] {
        for (width, height) in [(120, 40), (80, 24), (40, 12), (16, 6), (1, 1), (200, 60)] {
            let screen = app(path).frame(width, height);
            assert_eq!(
                screen.content.len(),
                width * height,
                "{path} at {width}×{height}"
            );
            assert!(
                screen
                    .content
                    .iter()
                    .all(|cell| !cell.symbol().chars().any(char::is_control))
            );
        }
    }
}

#[test]
fn keyboard_history_help_and_selection_keep_their_behavior() {
    let mut app = app("/");
    key(&mut app, KeyCode::Char('2'));
    assert_eq!(app.route, Route::Projects);
    app.frame(80, 24);
    key(&mut app, KeyCode::Char('j'));
    assert_eq!(app.selected, 1);
    key(&mut app, KeyCode::Esc);
    assert_eq!(app.route, Route::Home);
    key(&mut app, KeyCode::Char('?'));
    assert!(app.help);
    key(&mut app, KeyCode::Char('2'));
    assert_eq!(
        app.route,
        Route::Home,
        "the help modal must capture navigation"
    );
    key(&mut app, KeyCode::Esc);
    assert!(!app.help);
    assert!(key(&mut app, KeyCode::Char('q')));
}

#[test]
fn categories_reader_images_links_and_related_articles_work() {
    let mut blog = app("/blog/category/rust");
    assert_eq!(blog.visible_articles(), [0, 1]);
    key(&mut blog, KeyCode::Char('l'));
    assert_eq!(blog.visible_articles(), [2]);
    let mut reader = app("/blog/reader");
    let screen = reader.frame(120, 80);
    let visible = text(&screen);
    for label in [
        "Reader fixture",
        "Heading",
        "Strong",
        "List item",
        "Quote",
        "fn main()",
        "Related Articles",
        "Related fixture",
    ] {
        assert!(visible.contains(label), "missing reader text: {label}");
    }
    assert!(
        reader
            .links
            .iter()
            .any(|link| link.url == "https://example.com")
    );
    assert!(!visible.contains("Other fixture"));
}

#[test]
fn terminal_text_and_links_cannot_inject_control_sequences() {
    assert!(!theme::sanitize_text("text\x1b]52;c;evil\x07").contains('\x1b'));
    assert!(!theme::valid_url("javascript:alert(1)"));
    assert!(!theme::valid_url("https://example.com/\x1b]52;c;evil"));
    assert!(theme::valid_url("mailto:luis@example.com"));
    assert_eq!(theme::text_width("界a"), 3);
}

#[test]
fn published_routes_normalize_repeated_separators() {
    assert!(text(&app("/blog//reader").frame(120, 40)).contains("Reader fixture"));
    assert!(text(&app("/blog//category/rust").frame(120, 40)).contains("Related fixture"));
}

#[test]
fn horizontal_navigation_stays_in_the_project_grid() {
    let mut projects = app("/projects");
    projects.frame(80, 30);
    let first = projects.selected_link(false).unwrap();
    key(&mut projects, KeyCode::Char('l'));
    assert_eq!(
        projects.selected_link(false).as_deref(),
        Some(first.as_str())
    );
    projects.frame(200, 40);
    key(&mut projects, KeyCode::Char('l'));
    assert_ne!(
        projects.selected_link(false).as_deref(),
        Some(first.as_str())
    );
}

#[test]
fn article_code_remains_readable_in_narrow_terminals() {
    let mut reader = app("/blog/reader");
    reader.content["articles"][0]["body"] = json!(format!(
        "```rust\n    let value = {}tail_marker;\n```",
        "1 + ".repeat(35)
    ));
    let visible = text(&reader.frame(80, 40));
    assert!(visible.contains("    let value"));
    assert!(visible.contains("tail_marker;"));
}

#[test]
fn fenced_code_highlights_language_tokens() {
    let mut reader = app("/blog/reader");
    reader.content["articles"][0]["body"] = json!("```rust\nfn main() {}\n```");
    let screen = reader.frame(120, 40);
    let cells = screen.content.chunks(usize::from(screen.area.width));
    let (line, start) = cells
        .filter_map(|line| {
            let text = line.iter().map(|cell| cell.symbol()).collect::<String>();
            text.char_indices()
                .position(|(byte, _)| text[byte..].starts_with("fn main()"))
                .map(|index| (line, index))
        })
        .next()
        .expect("the fenced line renders");
    assert_ne!(line[start].modifier, line[start + 3].modifier);
}
