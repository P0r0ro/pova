//! A colour change that spreads out from the album art. The screen is drawn
//! once in the old colours and once in the new ones; this merges the two by
//! distance from the cover, with a soft edge between them. The drifting clouds
//! are made the same way.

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

    merge(below, above, |x, y| level(cover::ease((front - distance(x, y)) / edge)));
}

/// How thick the clouds are in each cell. Kept between frames: the visualizer
/// redraws far more often than the clouds move.
#[derive(Default)]
pub struct CloudMap {
    drawn: Option<(Rect, f32, Option<Rect>)>,
    levels: Vec<u8>,
}

impl CloudMap {
    /// The clouds once they've floated on by `phase` radians (the same again
    /// after a full turn). `clear` stays free of them.
    fn update(&mut self, area: Rect, phase: f32, clear: Option<Rect>) {
        if self.drawn == Some((area, phase, clear)) {
            return;
        }
        self.drawn = Some((area, phase, clear));
        self.levels.clear();
        for y in area.top()..area.bottom() {
            for x in area.left()..area.right() {
                self.levels.push(level(thickness(x, y, phase, clear)));
            }
        }
    }
}

fn thickness(x: u16, y: u16, phase: f32, clear: Option<Rect>) -> f32 {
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
}

/// Colour `below` like `above` in soft, slowly floating clouds.
pub fn clouds(below: &mut Buffer, above: &Buffer, map: &mut CloudMap, phase: f32, clear: Option<Rect>) {
    let area = below.area;
    map.update(area, phase, clear);
    let at = |x: u16, y: u16| (y - area.y) as usize * area.width as usize + (x - area.x) as usize;
    merge(below, above, |x, y| map.levels[at(x, y)]);
}

/// An amount from 0 to 1 as one of the blend steps.
fn level(amount: f32) -> u8 {
    (amount * LEVELS).round() as u8
}

/// Every step between two colours, worked out when first needed.
type Steps = [Option<Color>; LEVELS as usize + 1];

/// Blends between colours. Few pairs are in use at once, and neighbouring
/// cells mostly share one.
#[derive(Default)]
struct Blends {
    pairs: Vec<((Color, Color), Steps)>,
    last: usize,
}

impl Blends {
    fn get(&mut self, a: Color, b: Color, level: u8) -> Color {
        if a == b || level as f32 == LEVELS {
            return b;
        }
        if self.pairs.get(self.last).is_none_or(|(pair, _)| *pair != (a, b)) {
            self.last = self
                .pairs
                .iter()
                .position(|(pair, _)| *pair == (a, b))
                .unwrap_or_else(|| {
                    self.pairs.push(((a, b), [None; LEVELS as usize + 1]));
                    self.pairs.len() - 1
                });
        }
        *self.pairs[self.last].1[level as usize].get_or_insert_with(|| cover::mix(a, b, level as f32 / LEVELS))
    }
}

/// Blend the colours of two drawings of the same screen, cell by cell:
/// `level` is 0 for `below`, `LEVELS` for `above`.
fn merge(below: &mut Buffer, above: &Buffer, level: impl Fn(u16, u16) -> u8) {
    let area = below.area;
    let (mut fg, mut bg) = (Blends::default(), Blends::default());
    let places = (area.top()..area.bottom()).flat_map(|y| (area.left()..area.right()).map(move |x| (x, y)));
    for ((cell, new), (x, y)) in below.content.iter_mut().zip(&above.content).zip(places) {
        let level = level(x, y);
        // Images are left exactly as first drawn: kitty keeps the image's id
        // in the colour, and sixel or iTerm2 would send it all again.
        if level == 0 || cell.diff_option != CellDiffOption::None {
            continue;
        }
        cell.fg = fg.get(cell.fg, new.fg, level);
        cell.bg = bg.get(cell.bg, new.bg, level);
    }
}
