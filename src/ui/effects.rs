//! A theme's animated touches in the visualizer box (`theme[effect]`): snow,
//! embers, rain, petals and bubbles. They're drawn after the bars, only on cells
//! the bars left empty, so they always stay behind the music.
//!
//! Everything is a pure function of the time, so there's no state to keep
//! and nothing runs between frames: the effects move while pova redraws
//! (music playing) and hold still while it doesn't.

use std::sync::OnceLock;
use std::time::Instant;

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};

use crate::theme::Theme;

/// Seconds since the effects were first drawn.
pub fn now() -> f64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64()
}

/// Draw the theme's effects at time `t` (seconds) into `area`.
pub fn draw(buf: &mut Buffer, area: Rect, theme: &Theme, t: f64) {
    if area.width < 4 || area.height < 2 {
        return;
    }
    let e = theme.effects;
    if e.snow {
        snow(buf, area, theme, t);
    }
    if e.embers {
        embers(buf, area, theme, t);
    }
    if e.rain {
        rain(buf, area, theme, t);
    }
    if e.petals {
        petals(buf, area, theme, t);
    }
    if e.bubbles {
        bubbles(buf, area, theme, t);
    }
}

/// A repeatable pseudo-random number in 0..1 for (i, salt).
fn rand(i: u32, salt: u32) -> f64 {
    let mut x = i.wrapping_mul(0x9E37_79B9) ^ salt.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 16;
    x = x.wrapping_mul(0x7FEB_352D);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846C_A68B);
    x ^= x >> 16;
    x as f64 / u32::MAX as f64
}

/// Put `sym` at (x, y) inside `area` if the bars left that cell empty.
fn put(buf: &mut Buffer, area: Rect, x: i32, y: i32, sym: &str, style: Style) {
    if x < 0 || y < 0 || x >= area.width as i32 || y >= area.height as i32 {
        return;
    }
    if let Some(cell) = buf.cell_mut((area.x + x as u16, area.y + y as u16))
        && cell.symbol() == " "
    {
        cell.set_symbol(sym).set_style(style);
    }
}

fn snow(buf: &mut Buffer, area: Rect, theme: &Theme, t: f64) {
    let (w, h) = (area.width as f64, area.height as f64);
    let n = ((w * h) / 22.0).clamp(4.0, 140.0) as u32;
    for i in 0..n {
        let speed = 0.7 + rand(i, 2) * 1.3; // rows per second
        let y = (rand(i, 3) * h + t * speed) % h;
        let x = (rand(i, 1) * w + (t * 0.6 + i as f64).sin() * 1.5).rem_euclid(w);
        let sym = match rand(i, 4) {
            r if r < 0.6 => "·",
            r if r < 0.85 => "•",
            _ => "*",
        };
        let fg = if rand(i, 5) < 0.5 {
            theme.effect_fg
        } else {
            theme.effect_alt
        };
        put(buf, area, x as i32, y as i32, sym, Style::new().fg(fg));
    }
}

fn embers(buf: &mut Buffer, area: Rect, theme: &Theme, t: f64) {
    let (w, h) = (area.width as f64, area.height as f64);
    let n = ((w * h) / 45.0).clamp(3.0, 70.0) as u32;
    for i in 0..n {
        let speed = 1.0 + rand(i, 2) * 2.0;
        // A spark rises and fades over 1.3 heights, then starts again.
        let life = h * 1.3;
        let up = (rand(i, 3) * life + t * speed) % life;
        if up >= h {
            continue;
        }
        let y = h - 1.0 - up;
        let x = (rand(i, 1) * w + (t * 1.7 + i as f64 * 2.1).sin() * (0.5 + up * 0.15)).rem_euclid(w);
        let fade = (up / h) as f32;
        let sym = if fade < 0.4 {
            "•"
        } else if fade < 0.75 {
            "·"
        } else {
            "."
        };
        put(
            buf,
            area,
            x as i32,
            y as i32,
            sym,
            Style::new().fg(mix(theme.effect_fg, theme.effect_alt, fade)),
        );
    }
}

/// Half-width katakana and digits: one column each, like the film's rain.
const GLYPHS: &[char] = &[
    'ｱ', 'ｲ', 'ｳ', 'ｴ', 'ｵ', 'ｶ', 'ｷ', 'ｸ', 'ｹ', 'ｺ', 'ｻ', 'ｼ', 'ｽ', 'ｾ', 'ｿ', 'ﾀ', 'ﾁ', 'ﾂ', 'ﾃ', 'ﾄ', 'ﾅ', 'ﾆ', 'ﾇ',
    'ﾈ', 'ﾉ', 'ﾊ', 'ﾋ', 'ﾌ', 'ﾍ', 'ﾎ', 'ﾏ', 'ﾐ', 'ﾑ', 'ﾒ', 'ﾓ', 'ﾔ', 'ﾕ', 'ﾖ', 'ﾗ', 'ﾘ', 'ﾙ', 'ﾚ', 'ﾛ', 'ﾜ', '0', '1',
];

fn rain(buf: &mut Buffer, area: Rect, theme: &Theme, t: f64) {
    let (w, h) = (area.width as f64, area.height as f64);
    let n = (w / 3.0).clamp(2.0, 60.0) as u32;
    // Fade into the background; with the terminal's own background
    // (`theme_background = false`) there's no colour to blend with, so black.
    let fade_to = match theme.main_bg {
        c @ Color::Rgb(..) => c,
        _ => Color::Rgb(0, 0, 0),
    };
    for i in 0..n {
        let x = (rand(i, 1) * w) as i32;
        let speed = 6.0 + rand(i, 2) * 8.0;
        let len = 4 + (rand(i, 3) * 8.0) as i32;
        let cycle = h + len as f64 + rand(i, 4) * h;
        let head = ((rand(i, 5) * cycle + t * speed) % cycle) as i32;
        // The glyphs flicker a few times a second.
        let tick = (t * 4.0) as u32;
        for k in 0..len {
            let y = head - k;
            let g = GLYPHS
                [(rand(i.wrapping_mul(31).wrapping_add(y as u32), tick) * GLYPHS.len() as f64) as usize % GLYPHS.len()];
            let fg = if k == 0 {
                theme.effect_fg
            } else {
                mix(theme.effect_alt, fade_to, k as f32 / len as f32)
            };
            put(buf, area, x, y, &g.to_string(), Style::new().fg(fg));
        }
    }
}

fn petals(buf: &mut Buffer, area: Rect, theme: &Theme, t: f64) {
    let (w, h) = (area.width as f64, area.height as f64);
    let n = ((w * h) / 40.0).clamp(3.0, 70.0) as u32;
    for i in 0..n {
        let speed = 0.4 + rand(i, 2) * 0.6;
        let y = (rand(i, 3) * h + t * speed) % h;
        // Carried sideways by the wind, swaying as they fall.
        let x = (rand(i, 1) * w + t * (0.6 + rand(i, 6)) + (t * 0.9 + i as f64).sin() * 2.0).rem_euclid(w);
        let sym = if rand(i, 4) < 0.35 { "✿" } else { "·" };
        let fg = if rand(i, 5) < 0.5 {
            theme.effect_fg
        } else {
            theme.effect_alt
        };
        put(buf, area, x as i32, y as i32, sym, Style::new().fg(fg));
    }
}

fn bubbles(buf: &mut Buffer, area: Rect, theme: &Theme, t: f64) {
    let (w, h) = (area.width as f64, area.height as f64);
    let n = ((w * h) / 50.0).clamp(3.0, 60.0) as u32;
    for i in 0..n {
        let speed = 0.8 + rand(i, 2) * 1.4;
        let life = h * 1.2;
        let up = (rand(i, 3) * life + t * speed) % life;
        if up >= h {
            continue;
        }
        let y = h - 1.0 - up;
        let x = (rand(i, 1) * w + (t * 1.3 + i as f64 * 1.7).sin() * 1.2).rem_euclid(w);
        // They grow as they rise.
        let grown = up / h;
        let sym = if grown < 0.3 {
            "·"
        } else if grown < 0.7 {
            "o"
        } else if rand(i, 4) < 0.5 {
            "O"
        } else {
            "°"
        };
        let fg = if rand(i, 5) < 0.5 {
            theme.effect_fg
        } else {
            theme.effect_alt
        };
        put(buf, area, x as i32, y as i32, sym, Style::new().fg(fg));
    }
}

/// `a` blended toward `b` by `t` (0..1); non-RGB colours don't blend.
fn mix(a: Color, b: Color, t: f32) -> Color {
    match (a, b) {
        (Color::Rgb(r1, g1, b1), Color::Rgb(r2, g2, b2)) => {
            let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t.clamp(0.0, 1.0)).round() as u8;
            Color::Rgb(f(r1, r2), f(g1, g2), f(b1, b2))
        }
        _ if t < 0.5 => a,
        _ => b,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screen(theme: &str, t: f64, w: u16, h: u16) -> (Buffer, Vec<String>) {
        let theme = Theme::builtin(theme, true).unwrap();
        let area = Rect::new(0, 0, w, h);
        let mut buf = Buffer::empty(area);
        draw(&mut buf, area, &theme, t);
        let rows = (0..h)
            .map(|y| (0..w).map(|x| buf[(x, y)].symbol().to_string()).collect())
            .collect();
        (buf, rows)
    }

    #[test]
    fn snow_and_embers_draw_inside_the_box() {
        for name in ["christmas_classic", "christmas_fireplace"] {
            for t in [0.0, 3.3, 7.9, 120.5] {
                assert_eq!(screen(name, t, 60, 14).1.len(), 14);
            }
        }
        let (_, rows) = screen("christmas_frost", 2.0, 60, 14);
        assert!(rows.iter().any(|r| r.trim() != ""), "no snow");
        let (_, rows) = screen("christmas_fireplace", 2.0, 60, 14);
        assert!(rows.iter().any(|r| r.trim() != ""), "no embers");
        for name in ["matrix", "sakura", "deep_sea"] {
            let (_, rows) = screen(name, 2.0, 60, 14);
            assert!(rows.iter().any(|r| r.trim() != ""), "{name} drew nothing");
        }
    }

    #[test]
    fn effects_never_cover_the_bars() {
        let theme = Theme::builtin("matrix", true).unwrap();
        let area = Rect::new(0, 0, 40, 10);
        let mut buf = Buffer::empty(area);
        for y in 0..10 {
            buf[(20, y)].set_symbol("█");
        }
        for t in 0..50 {
            draw(&mut buf, area, &theme, t as f64 * 0.37);
        }
        assert!((0..10).all(|y| buf[(20, y)].symbol() == "█"));
    }

    #[test]
    fn themes_without_effects_draw_nothing() {
        let (_, rows) = screen("akatsuki", 5.0, 40, 8);
        assert!(rows.iter().all(|r| r.trim().is_empty()));
    }
}
