use super::{canvas::Canvas, theme::*};
use ratatui::style::{Color, Style};

pub(crate) fn palette(stops: [u32; 3], n: usize) -> Vec<Color> {
    (0..n)
        .map(|i| {
            let p = i as f64 / (n - 1) as f64 * 2.;
            let k = (p.floor() as usize).min(1);
            let t = p - k as f64;
            let mut c = 0;
            for shift in [16, 8, 0] {
                let a = ((stops[k] >> shift) & 255) as f64;
                let z = ((stops[k + 1] >> shift) & 255) as f64;
                c |= ((a + (z - a) * t).round() as u32) << shift;
            }
            rgb(c)
        })
        .collect()
}
pub(crate) fn warp(c: &mut Canvas, x: usize, y: usize, w: usize, h: usize, t: f64, hero: bool) {
    if w == 0 || h == 0 {
        return;
    }
    let (speed, swirl, scale, p) = if hero {
        (0.2, 0.5, 0.3, palette([0x09090b, SURFACE, FAINT], 8))
    } else {
        (0.08, 1.5, 0.5, palette([BRIGHT, SURFACE, FAINT], 10))
    };
    let t = t * speed;
    let sample = |xx: f64, yy: f64| {
        let mut u = xx * 2.5 / scale;
        let mut v = yy * 2.5 / scale;
        for i in 1..=6 {
            let i = i as f64;
            u += (swirl / i) * 1.6 * (v * 1.2 + t + i * 1.7).sin();
            v += (swirl / i) * 1.6 * (u * 0.9 - t * 0.8 + i * 2.3).cos()
        }
        let val = 0.5 + 0.5 * ((u + v) * 0.7 + t * 0.5).sin();
        p[((val * p.len() as f64).floor() as usize).min(p.len() - 1)]
    };
    for row in 0..h {
        for col in 0..w {
            let nx = col as f64 / (h * 2) as f64;
            c.put(
                x + col,
                y + row,
                "▀",
                Style::default()
                    .fg(sample(nx, row as f64 / h as f64))
                    .bg(sample(nx, (row as f64 + 0.5) / h as f64)),
            );
        }
    }
}
