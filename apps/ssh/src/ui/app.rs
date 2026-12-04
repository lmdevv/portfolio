use super::{
    canvas::Link,
    code::CodeBlocks,
    images::Images,
    pages::{categories, contact_links},
    routes::{Route, numbered},
    theme::*,
};
use crate::options::ImageMode;
use base64::{Engine, engine::general_purpose::STANDARD};
use crossterm::event::{
    Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEventKind,
};
use ratatui::layout::Rect;
use serde_json::Value;
use std::{
    io::{self, Write},
    time::{Duration, Instant},
};

#[derive(Clone)]
pub(crate) enum Action {
    Navigate(Route),
    HeroButton(usize),
    Project(usize),
    Contact(usize),
    Article(usize),
    Category(usize),
    Help,
}
#[derive(Clone)]
pub(crate) struct Hit {
    pub(crate) rect: Rect,
    pub(crate) action: Action,
}
pub(crate) struct App {
    pub(crate) content: Value,
    pub(crate) route: Route,
    pub(crate) history: Vec<Route>,
    pub(crate) focus: usize,
    pub(crate) selected: usize,
    pub(crate) category: usize,
    pub(crate) scroll: usize,
    pub(crate) max_scroll: usize,
    pub(crate) viewport: usize,
    pub(crate) project_columns: usize,
    pub(crate) help: bool,
    pub(crate) image_mode: ImageMode,
    pub(crate) motion: bool,
    pub(crate) frozen: f64,
    pub(crate) anchor: Instant,
    pub(crate) toast: Option<(String, Instant)>,
    pub(crate) hits: Vec<Hit>,
    pub(crate) links: Vec<Link>,
    pub(crate) ensure_selection: bool,
    pub(crate) images: Images,
    pub(crate) code_blocks: CodeBlocks,
}
impl App {
    pub(crate) fn new(
        mut assets: Value,
        route: Route,
        motion: bool,
        image_mode: ImageMode,
    ) -> Self {
        let category = if let Route::Blog(Some(ref cat)) = route {
            categories(&assets)
                .iter()
                .position(|v| v == cat)
                .map(|n| n + 1)
                .unwrap_or(0)
        } else {
            0
        };
        let images = Images::new(assets["images"].take());
        Self {
            content: assets,
            history: vec![route.clone()],
            route,
            focus: 0,
            selected: 0,
            category,
            scroll: 0,
            max_scroll: 0,
            viewport: 1,
            project_columns: 1,
            help: false,
            image_mode,
            motion,
            frozen: 0.,
            anchor: Instant::now(),
            toast: None,
            hits: vec![],
            links: vec![],
            ensure_selection: false,
            images,
            code_blocks: CodeBlocks::default(),
        }
    }
    pub(crate) fn now(&self) -> f64 {
        self.frozen
            + if self.motion {
                self.anchor.elapsed().as_secs_f64()
            } else {
                0.
            }
    }
    pub(crate) fn flash(&mut self, v: String) {
        self.toast = Some((v, Instant::now() + Duration::from_millis(2500)))
    }
    pub(crate) fn navigate(&mut self, route: Route) {
        if route == self.route {
            return;
        }
        self.history.push(route.clone());
        self.route = route;
        self.reset();
    }
    pub(crate) fn reset(&mut self) {
        self.code_blocks.clear();
        self.focus = 0;
        self.selected = 0;
        self.scroll = 0;
        self.ensure_selection = false;
        self.category = if let Route::Blog(Some(ref cat)) = self.route {
            categories(&self.content)
                .iter()
                .position(|v| v == cat)
                .map(|n| n + 1)
                .unwrap_or(0)
        } else {
            0
        };
    }
    pub(crate) fn back(&mut self) {
        if self.history.len() > 1 {
            self.history.pop();
            self.route = self.history.last().unwrap().clone();
            self.reset()
        } else {
            let parent = match self.route {
                Route::Home => return,
                Route::Article(_) | Route::Blog(Some(_)) => Route::Blog(None),
                _ => Route::Home,
            };
            self.navigate(parent)
        }
    }
    pub(crate) fn copy(&mut self, value: &str) -> io::Result<()> {
        let clean = sanitize_text(value).replace('\n', " ");
        write!(
            io::stdout(),
            "\x1b]52;c;{}\x07",
            STANDARD.encode(clean.as_bytes())
        )?;
        io::stdout().flush()?;
        self.flash(format!("Copied {clean}"));
        Ok(())
    }
    pub(crate) fn selected_link(&self, live: bool) -> Option<String> {
        match self.route {
            Route::Projects => {
                let p = items(&self.content["projects"]).get(self.selected)?;
                let url = if live {
                    text_field(&p["homepage"], "url")
                } else {
                    text_field(p, "url")
                };
                if url.is_empty() {
                    None
                } else {
                    Some(url.into())
                }
            }
            Route::Contact => contact_links(&self.content)
                .get(self.selected)
                .map(|v| display_url(text_field(v, "href"))),
            _ => None,
        }
    }
    pub(crate) fn visible_articles(&self) -> Vec<usize> {
        let cats = categories(&self.content);
        let cat = self.category.checked_sub(1).and_then(|n| cats.get(n));
        items(&self.content["articles"])
            .iter()
            .enumerate()
            .filter(|(_, a)| cat.is_none_or(|c| text_field(a, "category") == c))
            .map(|(i, _)| i)
            .collect()
    }
    pub(crate) fn category_next(&mut self, delta: isize) {
        let count = categories(&self.content).len() + 1;
        self.category = (self.category as isize + delta).rem_euclid(count as isize) as usize;
        self.selected = 0;
        self.scroll = 0;
    }
    pub(crate) fn act(&mut self, action: Action, hover: bool) {
        match action {
            Action::Navigate(r) if !hover => self.navigate(r),
            Action::HeroButton(i) => {
                self.focus = i;
                if !hover {
                    let r = if matches!(self.route, Route::Missing(_)) {
                        if i == 0 { Route::Home } else { Route::Projects }
                    } else {
                        [
                            Route::Contact,
                            Route::Projects,
                            Route::Experience,
                            Route::Blog(None),
                            Route::About,
                        ][i.min(4)]
                        .clone()
                    };
                    self.navigate(r)
                }
            }
            Action::Project(i) if !hover => {
                self.selected = i;
                self.ensure_selection = true
            }
            Action::Contact(i) if !hover => {
                self.selected = i;
                self.ensure_selection = true
            }
            Action::Article(i) if !hover => {
                let visible = self.visible_articles();
                if let Some(pos) = visible.iter().position(|n| *n == i) {
                    if pos == self.selected {
                        self.navigate(Route::Article(i))
                    } else {
                        self.selected = pos;
                        self.ensure_selection = true
                    }
                }
            }
            Action::Category(i) if !hover => {
                self.category = i;
                self.selected = 0;
                self.scroll = 0
            }
            Action::Help if !hover => self.help = true,
            _ => {}
        }
    }
    pub(crate) fn event(&mut self, event: Event) -> io::Result<bool> {
        match event {
            Event::Key(k) if k.kind != KeyEventKind::Release => return self.key(k),
            Event::Mouse(m) => {
                if self.help {
                    return Ok(false);
                }
                match m.kind {
                    MouseEventKind::ScrollDown => {
                        self.scroll = (self.scroll + 3).min(self.max_scroll)
                    }
                    MouseEventKind::ScrollUp => self.scroll = self.scroll.saturating_sub(3),
                    MouseEventKind::Down(MouseButton::Left) | MouseEventKind::Moved => {
                        let hover = m.kind == MouseEventKind::Moved;
                        if let Some(hit) = self
                            .hits
                            .iter()
                            .rev()
                            .find(|hit| hit.rect.contains((m.column, m.row).into()))
                            .cloned()
                        {
                            self.act(hit.action, hover)
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        Ok(false)
    }
    pub(crate) fn key(&mut self, k: KeyEvent) -> io::Result<bool> {
        let ctrl = k.modifiers.contains(KeyModifiers::CONTROL);
        if (!ctrl && k.code == KeyCode::Char('q')) || (ctrl && k.code == KeyCode::Char('c')) {
            return Ok(true);
        }
        if self.help {
            if matches!(k.code, KeyCode::Esc | KeyCode::Enter | KeyCode::Char('?')) {
                self.help = false
            }
            return Ok(false);
        }
        match k.code {
            KeyCode::Char('?') => self.help = true,
            KeyCode::Char('i') if !ctrl => {
                self.image_mode = self.image_mode.next();
                self.flash(format!("Images: {}", self.image_mode.as_str()))
            }
            KeyCode::Char('m') if !ctrl => {
                if self.motion {
                    self.frozen = self.now();
                    self.motion = false
                } else {
                    self.anchor = Instant::now();
                    self.motion = true
                }
                self.flash(format!("Motion {}", if self.motion { "on" } else { "off" }))
            }
            KeyCode::Char(c @ '1'..='6') => self.navigate(numbered(c as usize - '1' as usize)),
            KeyCode::Tab | KeyCode::BackTab => {
                let reverse =
                    k.code == KeyCode::BackTab || k.modifiers.contains(KeyModifiers::SHIFT);
                let n = match self.route.section() {
                    Some(section) => (section + if reverse { 5 } else { 1 }) % 6,
                    None if reverse => 4,
                    None => 0,
                };
                self.navigate(numbered(n))
            }
            KeyCode::Esc | KeyCode::Backspace => self.back(),
            KeyCode::PageDown | KeyCode::Char(' ') => {
                self.scroll = (self.scroll + (self.viewport / 2).max(1)).min(self.max_scroll)
            }
            KeyCode::PageUp => self.scroll = self.scroll.saturating_sub((self.viewport / 2).max(1)),
            KeyCode::Char('d') if ctrl => {
                self.scroll = (self.scroll + (self.viewport / 2).max(1)).min(self.max_scroll)
            }
            KeyCode::Char('u') if ctrl => {
                self.scroll = self.scroll.saturating_sub((self.viewport / 2).max(1))
            }
            KeyCode::Home | KeyCode::Char('g') => self.scroll = 0,
            KeyCode::End | KeyCode::Char('G') => self.scroll = self.max_scroll,
            KeyCode::Char('y') | KeyCode::Char('Y') => {
                if let Some(url) = self.selected_link(
                    k.code == KeyCode::Char('Y') || k.modifiers.contains(KeyModifiers::SHIFT),
                ) {
                    self.copy(&url)?
                }
            }
            KeyCode::Enter => match self.route {
                Route::Home | Route::Missing(_) => self.act(Action::HeroButton(self.focus), false),
                Route::Projects | Route::Contact => {
                    if let Some(url) = self.selected_link(false) {
                        self.copy(&url)?
                    }
                }
                Route::Blog(_) => {
                    if let Some(i) = self.visible_articles().get(self.selected) {
                        self.navigate(Route::Article(*i))
                    }
                }
                _ => {}
            },
            KeyCode::Left | KeyCode::Char('h') => self.horizontal(-1),
            KeyCode::Right | KeyCode::Char('l') => self.horizontal(1),
            KeyCode::Char('[') if matches!(self.route, Route::Blog(_)) => self.category_next(-1),
            KeyCode::Char(']') if matches!(self.route, Route::Blog(_)) => self.category_next(1),
            KeyCode::Down | KeyCode::Char('j') => self.vertical(1),
            KeyCode::Up | KeyCode::Char('k') => self.vertical(-1),
            _ => {}
        }
        Ok(false)
    }
    pub(crate) fn horizontal(&mut self, delta: isize) {
        match self.route {
            Route::Home => self.focus = (self.focus as isize + delta).rem_euclid(5) as usize,
            Route::Missing(_) => self.focus = (self.focus as isize + delta).rem_euclid(2) as usize,
            Route::Blog(_) => self.category_next(delta),
            Route::Projects if self.project_columns > 1 => self.vertical(delta),
            _ => {}
        }
    }
    pub(crate) fn vertical(&mut self, delta: isize) {
        let count = match self.route {
            Route::Projects => items(&self.content["projects"]).len(),
            Route::Contact => contact_links(&self.content).len(),
            Route::Blog(_) => self.visible_articles().len(),
            _ => {
                self.scroll =
                    (self.scroll as isize + delta).clamp(0, self.max_scroll as isize) as usize;
                return;
            }
        };
        if count > 0 {
            self.selected = (self.selected as isize + delta).clamp(0, count as isize - 1) as usize;
            self.ensure_selection = true
        }
    }
}
