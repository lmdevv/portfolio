use super::{
    app::{Action, App},
    canvas::Canvas,
    pages::*,
    routes::Route,
    theme::*,
    warp::warp,
    widgets::{footer, help},
};
use ratatui::{buffer::Buffer, style::Style};
use std::time::Instant;

impl App {
    pub(crate) fn frame(&mut self, w: usize, h: usize) -> Buffer {
        let w = w.clamp(1, 1000);
        let h = h.clamp(1, 400);
        let mut root = Canvas::new(w);
        root.fill(0, 0, w, h, Style::default().bg(rgb(BG)).fg(rgb(TEXT)));
        if w < 16 || h < 6 {
            root.text(0, 0, "Resize terminal", style(STRONG, true));
            return root.buffer(h);
        }
        if self
            .toast
            .as_ref()
            .is_some_and(|(_, deadline)| Instant::now() >= *deadline)
        {
            self.toast = None
        }
        let t = self.now();
        if matches!(self.route, Route::Home | Route::Missing(_)) {
            hero(
                &mut root,
                &self.content,
                &self.route,
                self.focus,
                h,
                t,
                self.toast.as_ref().map(|t| t.0.as_str()),
            )
        } else {
            let rail = if w >= 100 {
                32.min(w / 5)
            } else if w >= 70 {
                3
            } else {
                0
            };
            let margin = if rail > 3 { 2 } else { 0 };
            let x = if rail > 0 { rail + margin + 3 } else { 2 };
            warp(&mut root, margin, 1, rail, h - 2, t, false);
            let cw = w.saturating_sub(x + 3).max(1);
            let mut top = 1;
            let title = match self.route {
                Route::Projects => "Projects",
                Route::Experience => "Experience",
                Route::Blog(_) => "Blog",
                Route::About => "About Me",
                Route::Contact => "Let's Connect",
                _ => "",
            };
            if !title.is_empty() {
                if text_width(title) * 4 + 30 < w {
                    top += root.ascii(&self.content, "tiny", x, top, title, [BRIGHT, MUTED]);
                } else {
                    root.text(x, top, title, style(BRIGHT, true));
                    top += 1;
                }
                if self.route == Route::Projects {
                    root.text(
                        x,
                        top,
                        "j/k select · y copy repo · Y copy live link · links are clickable",
                        style(SUBTLE, false),
                    );
                    top += 1;
                }
                top += 1;
            }
            if matches!(self.route, Route::Blog(_)) {
                let cats = categories(&self.content);
                if !cats.is_empty() {
                    let mut xx = x;
                    for (i, label) in std::iter::once("All")
                        .chain(cats.iter().map(String::as_str))
                        .enumerate()
                    {
                        let n = text_width(label) + 4;
                        root.text(
                            xx,
                            top,
                            &format!("  {label}  "),
                            style(if i == self.category { BRIGHT } else { MUTED }, false)
                                .bg(rgb(if i == self.category { 0x3f3f46 } else { BG })),
                        );
                        root.hit(xx, top, n, 1, Action::Category(i));
                        xx += n + 1;
                    }
                    root.text(xx + 2, top, "← → category", style(FAINT, false));
                    top += 2;
                }
            }
            let mut content = Canvas::new(cw);
            let selected_rect = match self.route {
                Route::Projects => {
                    self.project_columns = if cw >= 110 { 2 } else { 1 };
                    project_page(
                        &mut content,
                        &self.content,
                        self.selected,
                        self.project_columns,
                    )
                }
                Route::Experience => {
                    experience_page(&mut content, &self.content);
                    None
                }
                Route::About => {
                    about_page(&mut content, &self.content, &self.images, self.image_mode);
                    None
                }
                Route::Contact => contact_page(&mut content, &self.content, self.selected),
                Route::Blog(_) => blog_page(
                    &mut content,
                    &self.content,
                    &self.visible_articles(),
                    self.selected,
                ),
                Route::Article(i) => {
                    article_page(
                        &mut content,
                        &self.content,
                        i,
                        &self.images,
                        self.image_mode,
                        &mut self.code_blocks,
                    );
                    None
                }
                _ => None,
            };
            content.ensure(content.rows.len());
            self.viewport = h.saturating_sub(top + 1).max(1);
            self.max_scroll = content.rows.len().saturating_sub(self.viewport);
            if self.ensure_selection {
                if let Some((y, hh)) = selected_rect {
                    if y < self.scroll || hh > self.viewport {
                        self.scroll = y
                    } else if y + hh > self.scroll + self.viewport {
                        self.scroll = y + hh - self.viewport
                    }
                }
                self.ensure_selection = false
            }
            self.scroll = self.scroll.min(self.max_scroll);
            root.copy_region(&content, x, top, self.scroll, self.viewport);
            if self.max_scroll > 0 && top < h - 1 {
                let visible = self.viewport;
                let pos = (self.scroll as f64 / self.max_scroll as f64 * ((visible - 1) * 2) as f64)
                    .round() as usize;
                root.put(
                    w - 1,
                    top + pos / 2,
                    if pos.is_multiple_of(2) { "▀" } else { "▄" },
                    style(FAINT, false),
                );
            }
            footer(
                &mut root,
                w,
                h,
                self.route.section(),
                self.toast.as_ref().map(|t| t.0.as_str()),
            );
        }
        if self.help {
            help(&mut root, w, h, self.image_mode, self.motion)
        }
        self.hits = root.hits.clone();
        self.links = root.links.clone();
        let mut buffer = root.buffer(h);
        if !self.help {
            self.images.render_graphics(&root.pictures, &mut buffer);
        }
        buffer
    }
}
