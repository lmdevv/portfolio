use super::{
    app::{Action, Hit},
    theme::*,
};
use ratatui::{
    buffer::{Buffer, Cell},
    layout::Rect,
    style::Style,
};
use serde_json::Value;
use unicode_width::UnicodeWidthChar;

#[derive(Clone)]
pub(crate) struct Link {
    pub(crate) rect: Rect,
    pub(crate) url: String,
}
#[derive(Clone)]
pub(crate) struct Picture {
    pub(crate) id: String,
    pub(crate) rect: Rect,
    pub(crate) cover: bool,
}
#[derive(Clone)]
pub(crate) struct Glyph {
    pub(crate) c: char,
    pub(crate) st: Style,
    pub(crate) link: Option<String>,
}
impl Glyph {
    pub(crate) fn new(c: char, st: Style) -> Self {
        Self { c, st, link: None }
    }
}
pub(crate) fn base_cell() -> Cell {
    let mut c = Cell::new(" ");
    c.set_style(Style::default().bg(rgb(BG)).fg(rgb(TEXT)));
    c
}
pub(crate) struct Canvas {
    pub(crate) w: usize,
    pub(crate) rows: Vec<Vec<Cell>>,
    pub(crate) hits: Vec<Hit>,
    pub(crate) links: Vec<Link>,
    pub(crate) pictures: Vec<Picture>,
}
impl Canvas {
    pub(crate) fn new(w: usize) -> Self {
        Self {
            w,
            rows: vec![],
            hits: vec![],
            links: vec![],
            pictures: vec![],
        }
    }
    pub(crate) fn ensure(&mut self, y: usize) {
        if y > 20000 {
            return;
        }
        while self.rows.len() <= y {
            self.rows.push(vec![base_cell(); self.w])
        }
    }
    pub(crate) fn put(&mut self, x: usize, y: usize, ch: &str, st: Style) {
        if x >= self.w || y > 20000 {
            return;
        }
        self.ensure(y);
        let c = &mut self.rows[y][x];
        c.set_symbol(ch);
        c.set_style(st);
        c.modifier = st.add_modifier;
    }
    pub(crate) fn text(&mut self, x: usize, y: usize, v: &str, st: Style) {
        let mut xx = x;
        for ch in sanitize_text(v).chars() {
            if ch == '\n' {
                break;
            }
            let cw = ch.width().unwrap_or(0);
            if cw == 0 {
                continue;
            }
            if ch != ' ' || st.bg.is_some() {
                self.put(xx, y, &ch.to_string(), st)
            }
            if cw == 2 && xx + 1 < self.w {
                self.put(xx + 1, y, "", st)
            }
            xx += cw;
        }
    }
    pub(crate) fn fill(&mut self, x: usize, y: usize, w: usize, h: usize, st: Style) {
        for yy in y..y + h {
            for xx in x..(x + w).min(self.w) {
                self.put(xx, yy, " ", st)
            }
        }
    }
    pub(crate) fn rule(&mut self, x: usize, y: usize, w: usize, ch: &str, fg: u32) {
        for xx in x..(x + w).min(self.w) {
            self.put(xx, y, ch, style(fg, false))
        }
    }
    pub(crate) fn bordered_box(
        &mut self,
        x: usize,
        y: usize,
        w: usize,
        h: usize,
        fg: u32,
        title: Option<&str>,
    ) {
        if w < 2 || h < 2 {
            return;
        }
        self.fill(x, y, w, h, Style::default().bg(rgb(BG)));
        self.rule(x + 1, y, w - 2, "─", fg);
        self.rule(x + 1, y + h - 1, w - 2, "─", fg);
        for yy in y + 1..y + h - 1 {
            self.put(x, yy, "│", style(fg, false));
            self.put(x + w - 1, yy, "│", style(fg, false));
        }
        for (xx, yy, ch) in [
            (x, y, "╭"),
            (x + w - 1, y, "╮"),
            (x, y + h - 1, "╰"),
            (x + w - 1, y + h - 1, "╯"),
        ] {
            self.put(xx, yy, ch, style(fg, false));
        }
        if let Some(t) = title {
            self.text(x + 2, y, t, style(fg, false));
        }
    }
    pub(crate) fn hit(&mut self, x: usize, y: usize, w: usize, h: usize, action: Action) {
        self.hits.push(Hit {
            rect: Rect::new(x as u16, y as u16, w.min(65535) as u16, h.min(65535) as u16),
            action,
        })
    }
    pub(crate) fn link(&mut self, x: usize, y: usize, v: &str, url: &str, st: Style) {
        self.text(x, y, v, st);
        if valid_url(url) {
            self.links.push(Link {
                rect: Rect::new(
                    x as u16,
                    y as u16,
                    text_width(v).min(self.w.saturating_sub(x)) as u16,
                    1,
                ),
                url: url.into(),
            });
        }
    }
    pub(crate) fn paragraph(&mut self, x: usize, y: usize, w: usize, v: &str, st: Style) -> usize {
        let glyphs = sanitize_text(v)
            .chars()
            .map(|c| Glyph::new(c, st))
            .collect::<Vec<_>>();
        self.rich(x, y, w, &glyphs)
    }
    pub(crate) fn rich(&mut self, x: usize, y: usize, w: usize, glyphs: &[Glyph]) -> usize {
        let lines = wrap_glyphs(glyphs, w.max(1));
        for (dy, line) in lines.iter().enumerate() {
            let mut xx = x;
            for g in line {
                let n = g.c.width().unwrap_or(0);
                self.text(xx, y + dy, &g.c.to_string(), g.st);
                if let Some(url) = &g.link
                    && valid_url(url)
                {
                    if let Some(last) = self.links.last_mut()
                        && last.url == *url
                        && last.rect.y as usize == y + dy
                        && last.rect.right() as usize == xx
                    {
                        last.rect.width += n as u16;
                        xx += n;
                        continue;
                    }
                    self.links.push(Link {
                        rect: Rect::new(xx as u16, (y + dy) as u16, n as u16, 1),
                        url: url.clone(),
                    });
                }
                xx += n;
            }
        }
        lines.len()
    }
    pub(crate) fn ascii(
        &mut self,
        a: &Value,
        font: &str,
        x: usize,
        y: usize,
        v: &str,
        colors: [u32; 2],
    ) -> usize {
        let f = &a["fonts"][font];
        let mut xx = x;
        for ch in v.to_uppercase().chars() {
            let g = &f["chars"][ch.to_string()];
            for (dy, row) in items(&g["rows"]).iter().enumerate() {
                for (dx, c) in items(row).iter().enumerate() {
                    if text_field(c, "c") != " " {
                        self.put(
                            xx + dx,
                            y + dy,
                            text_field(c, "c"),
                            style(colors[c["ci"].as_u64().unwrap_or(0).min(1) as usize], false),
                        )
                    }
                }
            }
            xx += g["width"].as_u64().unwrap_or(1) as usize
                + f["letterspace_size"].as_u64().unwrap_or(1) as usize;
        }
        f["lines"].as_u64().unwrap_or(2) as usize
    }
    pub(crate) fn pills(&mut self, x: usize, y: usize, w: usize, items: &[Value]) -> usize {
        let mut xx = x;
        let mut yy = y;
        for item in items {
            let label = as_str(item);
            let n = text_width(label) + 2;
            if xx > x && xx + n > x + w {
                xx = x;
                yy += 1
            }
            self.text(
                xx,
                yy,
                &format!(" {label} "),
                style(MUTED, false).bg(rgb(SURFACE)),
            );
            xx += n + 1;
        }
        yy - y + usize::from(!items.is_empty())
    }
    pub(crate) fn copy_region(
        &mut self,
        source: &Canvas,
        x: usize,
        y: usize,
        offset: usize,
        height: usize,
    ) {
        for (dy, row) in source.rows.iter().skip(offset).take(height).enumerate() {
            self.ensure(y + dy);
            for (dx, c) in row.iter().enumerate() {
                if x + dx < self.w {
                    self.rows[y + dy][x + dx] = c.clone()
                }
            }
        }
        for hit in &source.hits {
            if let Some(rect) = translate(hit.rect, x, y, offset, height) {
                self.hits.push(Hit {
                    rect,
                    action: hit.action.clone(),
                })
            }
        }
        for link in &source.links {
            if let Some(rect) = translate(link.rect, x, y, offset, height) {
                self.links.push(Link {
                    rect,
                    url: link.url.clone(),
                })
            }
        }
        for p in &source.pictures {
            if p.rect.y as usize >= offset && p.rect.bottom() as usize <= offset + height {
                let rect = Rect::new(
                    p.rect.x + x as u16,
                    p.rect.y - offset as u16 + y as u16,
                    p.rect.width,
                    p.rect.height,
                );
                self.pictures.push(Picture {
                    id: p.id.clone(),
                    rect,
                    cover: p.cover,
                })
            }
        }
    }
    pub(crate) fn buffer(&self, h: usize) -> Buffer {
        let mut b = Buffer::filled(Rect::new(0, 0, self.w as u16, h as u16), base_cell());
        for (y, row) in self.rows.iter().take(h).enumerate() {
            for (x, c) in row.iter().enumerate() {
                b[(x as u16, y as u16)] = c.clone();
            }
        }
        b
    }
}
pub(crate) fn translate(r: Rect, x: usize, y: usize, offset: usize, h: usize) -> Option<Rect> {
    let top = (r.y as usize).max(offset);
    let bottom = (r.bottom() as usize).min(offset + h);
    if bottom <= top {
        return None;
    }
    Some(Rect::new(
        r.x + x as u16,
        (top - offset + y) as u16,
        r.width,
        (bottom - top) as u16,
    ))
}
pub(crate) fn wrap_glyphs(g: &[Glyph], w: usize) -> Vec<Vec<Glyph>> {
    let mut lines = vec![];
    let mut start = 0;
    while start < g.len() {
        let mut end = start;
        let mut used = 0;
        let mut breakpoint = None;
        while end < g.len() {
            if g[end].c == '\n' {
                break;
            }
            let cw = g[end].c.width().unwrap_or(0);
            if used + cw > w {
                break;
            }
            if g[end].c == ' ' {
                breakpoint = Some(end)
            } else if g[end].c == '-' {
                breakpoint = Some(end + 1)
            }
            used += cw;
            end += 1;
        }
        if end == start && g[end].c != '\n' {
            end += 1
        }
        if end < g.len()
            && g[end].c != '\n'
            && g[end].c != ' '
            && let Some(p) = breakpoint
            && p > start
        {
            end = p
        }
        lines.push(g[start..end].to_vec());
        start = end;
        if start < g.len() && g[start].c == '\n' {
            start += 1
        } else {
            while start < g.len() && g[start].c == ' ' {
                start += 1
            }
        }
    }
    if lines.is_empty() {
        lines.push(vec![])
    }
    lines
}
pub(crate) fn wrap(v: &str, w: usize) -> Vec<String> {
    wrap_glyphs(
        &sanitize_text(v)
            .chars()
            .map(|c| Glyph::new(c, style(TEXT, false)))
            .collect::<Vec<_>>(),
        w.max(1),
    )
    .iter()
    .map(|l| l.iter().map(|g| g.c).collect())
    .collect()
}
