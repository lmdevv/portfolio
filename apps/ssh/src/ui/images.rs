use super::{
    canvas::{Canvas, Picture, wrap},
    theme::*,
};
use crate::options::ImageMode;
use base64::{Engine, engine::general_purpose::STANDARD};
use image::{DynamicImage, imageops::FilterType};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
    widgets::Widget,
};
use ratatui_image::{
    Image, Resize,
    picker::{Picker, ProtocolType},
    protocol::Protocol,
};
use serde_json::Value;
use std::{cell::OnceCell, collections::HashMap};

pub(crate) struct Images {
    sources: HashMap<String, Source>,
    pub(crate) picker: Picker,
    pub(crate) protocols: HashMap<String, Protocol>,
}

struct Source {
    encoded: String,
    decoded: OnceCell<Option<DynamicImage>>,
}

impl Images {
    pub(crate) fn new(images: Value) -> Self {
        let sources = match images {
            Value::Object(images) => images
                .into_iter()
                .filter_map(|(id, value)| match value {
                    Value::String(encoded) => Some((
                        id,
                        Source {
                            encoded,
                            decoded: OnceCell::new(),
                        },
                    )),
                    _ => None,
                })
                .collect(),
            _ => HashMap::new(),
        };
        Self {
            sources,
            picker: Picker::halfblocks(),
            protocols: HashMap::new(),
        }
    }

    pub(crate) fn get(&self, id: &str) -> Option<&DynamicImage> {
        let source = self.sources.get(id)?;
        source
            .decoded
            .get_or_init(|| {
                let bytes = STANDARD.decode(&source.encoded).ok()?;
                image::load_from_memory(&bytes).ok()
            })
            .as_ref()
    }
    pub(crate) fn picture(
        &self,
        c: &mut Canvas,
        id: &str,
        alt: &str,
        area: Rect,
        mode: ImageMode,
        cover: bool,
    ) -> usize {
        let (x, y, w, h) = (
            usize::from(area.x),
            usize::from(area.y),
            usize::from(area.width),
            usize::from(area.height),
        );
        if mode == ImageMode::Alt {
            return alt_picture(c, x, y, w, alt);
        }
        let Some(img) = self.get(id) else {
            return alt_picture(c, x, y, w, alt);
        };
        if w == 0 || h == 0 {
            return 0;
        }
        if mode == ImageMode::Ascii {
            let aspect = img.width() as f64 / img.height() as f64;
            let mut cols = w;
            let mut rows = (w as f64 / aspect / 2.).round().max(1.) as usize;
            if rows > h {
                rows = h;
                cols = ((h * 2) as f64 * aspect).round().min(w as f64).max(1.) as usize
            }
            let resized = img
                .resize_exact(cols as u32, rows as u32, FilterType::Triangle)
                .to_rgb8();
            let values: Vec<_> = resized
                .pixels()
                .map(|p| 0.2126 * p[0] as f64 + 0.7152 * p[1] as f64 + 0.0722 * p[2] as f64)
                .collect();
            let low = values.iter().copied().fold(255., f64::min);
            let high = values.iter().copied().fold(0., f64::max);
            let ramp: Vec<_> =
                " .'`^\",:;Il!i><~+_-?][}{1)(|/tfjrxnuvczXYUJCLQ0OZmwqpdbkhao*#MW&8%B@$"
                    .chars()
                    .collect();
            for yy in 0..rows {
                for xx in 0..cols {
                    let p = resized.get_pixel(xx as u32, yy as u32);
                    let l = ((values[yy * cols + xx] - low) / (high - low).max(0.001)).powf(0.9);
                    let ch = ramp[(l * (ramp.len() - 1) as f64).round() as usize];
                    c.put(
                        x + (w - cols) / 2 + xx,
                        y + (h - rows) / 2 + yy,
                        &ch.to_string(),
                        Style::default().fg(Color::Rgb(
                            (89.25 + p[0] as f64 * 0.65).round() as u8,
                            (89.25 + p[1] as f64 * 0.65).round() as u8,
                            (89.25 + p[2] as f64 * 0.65).round() as u8,
                        )),
                    );
                }
            }
            return h;
        }
        let pixels = if cover {
            img.resize_to_fill((w * 2) as u32, (h * 2) as u32, FilterType::Triangle)
        } else {
            img.resize_exact((w * 2) as u32, (h * 2) as u32, FilterType::Triangle)
        }
        .to_rgb8();
        let symbols = [
            " ", "▘", "▝", "▀", "▖", "▌", "▞", "▛", "▗", "▚", "▐", "▜", "▄", "▙", "▟", "█",
        ];
        for yy in 0..h {
            for xx in 0..w {
                let p = [
                    pixels.get_pixel((xx * 2) as u32, (yy * 2) as u32).0,
                    pixels.get_pixel((xx * 2 + 1) as u32, (yy * 2) as u32).0,
                    pixels.get_pixel((xx * 2) as u32, (yy * 2 + 1) as u32).0,
                    pixels.get_pixel((xx * 2 + 1) as u32, (yy * 2 + 1) as u32).0,
                ];
                let mut best = (f64::MAX, 0, [0u8; 3], [0u8; 3]);
                for mask in 1..8 {
                    let mut mean = [[0.; 3]; 2];
                    let mut count = [0.; 2];
                    for (i, p) in p.iter().enumerate() {
                        let group = usize::from(mask & (1 << i) != 0);
                        count[group] += 1.;
                        for j in 0..3 {
                            mean[group][j] += p[j] as f64
                        }
                    }
                    for g in 0..2 {
                        for component in &mut mean[g] {
                            *component /= count[g]
                        }
                    }
                    let mut err = 0.;
                    for (i, p) in p.iter().enumerate() {
                        let g = usize::from(mask & (1 << i) != 0);
                        for j in 0..3 {
                            err += (p[j] as f64 - mean[g][j]).powi(2)
                        }
                    }
                    if err < best.0 {
                        best = (
                            err,
                            mask,
                            mean[1].map(|v| v.round() as u8),
                            mean[0].map(|v| v.round() as u8),
                        );
                    }
                }
                let (_, mask, fg, bg) = best;
                c.put(
                    x + xx,
                    y + yy,
                    symbols[mask],
                    Style::default()
                        .fg(Color::Rgb(fg[0], fg[1], fg[2]))
                        .bg(Color::Rgb(bg[0], bg[1], bg[2])),
                );
            }
        }
        if mode == ImageMode::Auto
            && matches!(
                self.picker.protocol_type(),
                ProtocolType::Kitty | ProtocolType::Sixel | ProtocolType::Iterm2
            )
        {
            c.pictures.push(Picture {
                id: id.into(),
                rect: Rect::new(x as u16, y as u16, w as u16, h as u16),
                cover,
            });
        }
        h
    }
    pub(crate) fn render_graphics(&mut self, pictures: &[Picture], b: &mut Buffer) {
        for p in pictures {
            let key = format!("{}:{}x{}:{}", p.id, p.rect.width, p.rect.height, p.cover);
            if !self.protocols.contains_key(&key)
                && let Some(img) = self.get(&p.id)
            {
                let resize = if p.cover {
                    Resize::Crop(None)
                } else {
                    Resize::Fit(None)
                };
                if let Ok(protocol) = self.picker.new_protocol(img.clone(), p.rect.into(), resize) {
                    self.protocols.insert(key.clone(), protocol);
                }
            }
            if let Some(protocol) = self.protocols.get(&key) {
                Image::new(protocol).render(p.rect, b)
            }
        }
    }
}
pub(crate) fn alt_picture(c: &mut Canvas, x: usize, y: usize, w: usize, alt: &str) -> usize {
    let w = w.clamp(4, 60);
    let h = wrap(alt, w.saturating_sub(4)).len() + 2;
    c.bordered_box(x, y, w, h, FAINT, Some(" image "));
    c.paragraph(
        x + 2,
        y + 1,
        w - 3,
        if alt.trim().is_empty() {
            "Image without a description"
        } else {
            alt
        },
        style(MUTED, false).add_modifier(Modifier::ITALIC),
    );
    h
}
