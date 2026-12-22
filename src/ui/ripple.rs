//! A colour change that spreads out from the album art. The screen is drawn
//! once in the old colours and once in the new ones; this merges the two by
//! distance from the cover, with a soft edge between them. The drifting clouds
//! are made the same way.

use std::collections::HashMap;

use ratatui::buffer::{Buffer, CellDiffOption};
use ratatui::layout::Rect;
use ratatui::style::Color;

use crate::cover;

/// Width of the soft edge, as a part of the way to the farthest corner.
const EDGE: f32 = 0.35;
/// Blend steps across the edge; more can't be told apart.
const LEVELS: f32 = 32.0;

/// Colour `below` like `above` in a circle around `centre`, `t` (0 to 1) of
/// the way to covering everything. Both hold the same screen.
pub fn spread(below: &mut Buffer, above: &Buffer, centre: (u16, u16), t: f32) {
    let area = below.area;
    // Cells are about twice as tall as wide.
    let distance = |x: u16, y: u16| {
        let dx = x as f32 - centre.0 as f32;
        let dy = (y as f32 - centre.1 as f32) * 2.0;
        dx.hypot(dy)
    };
    let (right, bottom) = (area.right().saturating_sub(1), area.bottom().saturating_sub(1));
    let reach = [(area.x, area.y), (right, area.y), (area.x, bottom), (right, bottom)]
        .into_iter()
        .map(|(x, y)| distance(x, y))
        .fold(1.0, f32::max);
    let edge = reach * EDGE;
    let front = cover::ease(t) * (reach + edge);

    merge(below, above, |x, y| cover::ease((front - distance(x, y)) / edge));
}

/// Colour `below` like `above` in soft clouds that have floated on by `phase`
/// radians (the same again after a full turn). `clear` stays free of them.
pub fn clouds(below: &mut Buffer, above: &Buffer, phase: f32, clear: Option<Rect>) {
    merge(below, above, |x, y| {
        // Columns; cells are about twice as tall as wide.
        let (u, v) = (x as f32 / 18.0, y as f32 / 9.0);
        // Three slow waves in different directions, so no pattern shows.
        let sum = (u + 0.6 * v - phase).sin()
            + (0.55 * u - 0.9 * v + phase + 1.0).sin()
            + (1.3 * v - 0.4 * u - phase + 4.0).sin();
        let amount = cover::ease((sum + 0.6) / 2.2);
        let Some(c) = clear else { return amount };
        let gap = |p: u16, from: u16, len: u16| {
            let (p, from, to) = (p as f32, from as f32, (from + len) as f32 - 1.0);
            (from - p).max(p - to).max(0.0)
        };
        let away = gap(x, c.x, c.width).hypot(gap(y, c.y, c.height) * 2.0);
        amount * cover::ease(away / 12.0)
    });
}

/// Blend the colours of two drawings of the same screen, cell by cell:
/// `amount` is 0 for `below`, 1 for `above`.
fn merge(below: &mut Buffer, above: &Buffer, amount: impl Fn(u16, u16) -> f32) {
    let area = below.area;
    // Few colours are in use at once, so most blends repeat.
    let mut blends: HashMap<(Color, Color, u8), Color> = HashMap::new();
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            let level = (amount(x, y) * LEVELS).round();
            let cell = &mut below[(x, y)];
            // Images are left exactly as first drawn: kitty keeps the image's
            // id in the colour, and sixel or iTerm2 would send it all again.
            if level == 0.0 || cell.diff_option != CellDiffOption::None {
                continue;
            }
            let new = &above[(x, y)];
            let mut blend = |a: Color, b: Color| {
                if a == b || level == LEVELS {
                    return b;
                }
                *blends
                    .entry((a, b, level as u8))
                    .or_insert_with(|| cover::mix(a, b, level / LEVELS))
            };
            cell.fg = blend(cell.fg, new.fg);
            cell.bg = blend(cell.bg, new.bg);
        }
    }
}
