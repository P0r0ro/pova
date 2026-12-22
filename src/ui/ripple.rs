//! A colour change that spreads out from the album art. The screen is drawn
//! once in the old colours and once in the new ones; this merges the two by
//! distance from the cover, with a soft edge between them.

use std::collections::HashMap;

use ratatui::buffer::{Buffer, CellDiffOption};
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

    // Few colours are in use at once, so most blends repeat.
    let mut blends: HashMap<(Color, Color, u8), Color> = HashMap::new();
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            let level = (cover::ease((front - distance(x, y)) / edge) * LEVELS).round();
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
