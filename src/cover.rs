//! Cover colours: a theme made from the current song's album art.
//!
//! The cover only decides the hues and how strong they are. How light each
//! part is gets decided here, on an always dark background, so text stays
//! readable whatever the picture. Colours are worked out and blended in
//! OKLab, where equal steps look equal and blends don't turn muddy.

use std::f32::consts::{PI, TAU};
use std::time::Duration;

use image::DynamicImage;
use ratatui::style::Color;

use crate::theme::Theme;

type Srgb = (u8, u8, u8);

/// How long the colours take to change to the next cover's.
pub const CHANGE: Duration = Duration::from_millis(1200);
/// How long a ripple takes to cross the screen.
pub const RIPPLE: Duration = Duration::from_millis(2000);
/// Time between colour steps of a change (about 30 a second).
pub const STEP: Duration = Duration::from_millis(33);
/// Time between steps of the slow drift.
pub const DRIFT_STEP: Duration = Duration::from_millis(100);
/// Seconds for the drifting clouds to move on by one.
pub const DRIFT_PERIOD: f32 = 16.0;

// ───────────────────────────── OKLab ─────────────────────────────

fn to_linear(c: u8) -> f32 {
    let c = c as f32 / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn from_linear(c: f32) -> f32 {
    if c <= 0.0031308 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

/// sRGB to OKLab (Björn Ottosson's matrices).
fn oklab((r, g, b): Srgb) -> [f32; 3] {
    let (r, g, b) = (to_linear(r), to_linear(g), to_linear(b));
    let l = (0.412_221_47 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    [
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    ]
}

/// OKLab to linear RGB; values outside 0..1 are colours a screen can't show.
fn to_linear_rgb([l, a, b]: [f32; 3]) -> [f32; 3] {
    let l_ = (l + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
    let m_ = (l - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
    let s_ = (l - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
    [
        4.076_741_7 * l_ - 3.307_711_6 * m_ + 0.230_969_94 * s_,
        -1.268_438 * l_ + 2.609_757_4 * m_ - 0.341_319_38 * s_,
        -0.004_196_086_3 * l_ - 0.703_418_6 * m_ + 1.707_614_7 * s_,
    ]
}

fn srgb(lab: [f32; 3]) -> Srgb {
    let [r, g, b] = to_linear_rgb(lab).map(|c| (from_linear(c.clamp(0.0, 1.0)) * 255.0).round() as u8);
    (r, g, b)
}

/// A colour from lightness, strength and hue, weakened until a screen can show it.
fn oklch(l: f32, mut c: f32, h: f32) -> Srgb {
    let lab = |c: f32| [l, c * h.cos(), c * h.sin()];
    while c > 0.0 && to_linear_rgb(lab(c)).iter().any(|v| !(-0.001..=1.001).contains(v)) {
        c -= 0.005;
    }
    srgb(lab(c.max(0.0)))
}

/// `a` to `b`, `t` from 0 to 1.
pub fn mix_rgb(a: Srgb, b: Srgb, t: f32) -> Srgb {
    if t <= 0.0 || a == b {
        return a;
    }
    if t >= 1.0 {
        return b;
    }
    let (x, y) = (oklab(a), oklab(b));
    srgb(std::array::from_fn(|i| x[i] + (y[i] - x[i]) * t))
}

/// Like `mix_rgb`; the terminal's own colours can't be blended, so they
/// switch halfway.
pub fn mix(a: Color, b: Color, t: f32) -> Color {
    match (a, b) {
        (Color::Rgb(r, g, b), Color::Rgb(x, y, z)) => {
            let c = mix_rgb((r, g, b), (x, y, z), t);
            Color::Rgb(c.0, c.1, c.2)
        }
        _ if t < 0.5 => a,
        _ => b,
    }
}

/// Slow start and end for the changes.
pub fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// WCAG contrast between two colours, 1 to 21.
fn contrast(a: Srgb, b: Srgb) -> f32 {
    let lum = |(r, g, b): Srgb| 0.2126 * to_linear(r) + 0.7152 * to_linear(g) + 0.0722 * to_linear(b);
    let (a, b) = (lum(a) + 0.05, lum(b) + 0.05);
    a.max(b) / a.min(b)
}

/// A colour at least `min` contrast away from `bg` (which is dark): lighter
/// than asked for when needed.
fn readable(mut l: f32, c: f32, h: f32, bg: Srgb, min: f32) -> Srgb {
    loop {
        let out = oklch(l, c, h);
        if l >= 1.0 || contrast(out, bg) >= min {
            return out;
        }
        l += 0.02;
    }
}

// ───────────────────────────── palette ─────────────────────────────

/// A hue (radians) and how strong it is.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Tint {
    hue: f32,
    chroma: f32,
}

/// The colours that stand for a cover.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    /// The colour that covers most of the picture, for the background.
    base: Tint,
    /// Up to three hues that stand out, strongest first. Covers with fewer
    /// repeat the first one.
    accents: [Tint; 3],
}

const BINS: usize = 36;

/// Added-up colours of one 10° slice of the colour wheel.
#[derive(Clone, Copy, Default)]
struct Bin {
    a: f32,
    b: f32,
    count: f32,
    weight: f32,
}

/// The colour around bin `i` (its neighbours included, so a hue on the edge
/// between two bins isn't split).
fn tint_at(bins: &[Bin; BINS], i: usize) -> Tint {
    let near = [(i + BINS - 1) % BINS, i, (i + 1) % BINS].map(|j| bins[j]);
    let sum = |f: fn(&Bin) -> f32| near.iter().map(f).sum::<f32>();
    let (a, b, n) = (sum(|x| x.a), sum(|x| x.b), sum(|x| x.count).max(1.0));
    Tint {
        hue: b.atan2(a),
        chroma: a.hypot(b) / n,
    }
}

fn smoothed(bins: &[Bin; BINS], i: usize, f: fn(&Bin) -> f32) -> f32 {
    f(&bins[(i + BINS - 1) % BINS]) + f(&bins[i]) + f(&bins[(i + 1) % BINS])
}

fn hue_distance(a: f32, b: f32) -> f32 {
    let d = (a - b).abs() % TAU;
    d.min(TAU - d)
}

impl Palette {
    pub fn from_image(img: &DynamicImage) -> Palette {
        let small = img.thumbnail(64, 64).to_rgb8();
        let mut bins = [Bin::default(); BINS];
        let mut colourful = 0usize;
        for p in small.pixels() {
            let [l, a, b] = oklab((p[0], p[1], p[2]));
            let chroma = a.hypot(b);
            // Greys, and shadows too dark for their hue to be visible.
            if chroma < 0.03 || l < 0.15 {
                continue;
            }
            colourful += 1;
            let i = ((b.atan2(a) + PI) / TAU * BINS as f32) as usize % BINS;
            bins[i].a += a;
            bins[i].b += b;
            bins[i].count += 1.0;
            // Strong colours stand out more than large pale areas.
            bins[i].weight += chroma * chroma;
        }
        let total = (small.width() * small.height()).max(1) as f32;
        if (colourful as f32) < total * 0.03 {
            let grey = Tint { hue: 0.0, chroma: 0.0 };
            return Palette {
                base: grey,
                accents: [grey; 3],
            };
        }

        let strongest = |f: fn(&Bin) -> f32, away: &[Tint]| {
            (0..BINS)
                .filter(|&i| bins[i].count > 0.0)
                .filter(|&i| {
                    let h = tint_at(&bins, i).hue;
                    away.iter().all(|t| hue_distance(t.hue, h) >= 40f32.to_radians())
                })
                .max_by(|&a, &b| smoothed(&bins, a, f).total_cmp(&smoothed(&bins, b, f)))
        };
        let base = strongest(|b| b.count, &[]).map(|i| tint_at(&bins, i)).unwrap();
        let first = strongest(|b| b.weight, &[]).unwrap();
        let mut accents = vec![tint_at(&bins, first)];
        let enough = smoothed(&bins, first, |b| b.weight) * 0.06;
        while accents.len() < 3 {
            match strongest(|b| b.weight, &accents) {
                Some(i) if smoothed(&bins, i, |b| b.weight) >= enough => accents.push(tint_at(&bins, i)),
                _ => break,
            }
        }
        let first = accents[0];
        accents.resize(3, first);
        Palette {
            base,
            accents: [accents[0], accents[1], accents[2]],
        }
    }

    /// A full theme in these colours. The name and the effects (snow, rain)
    /// stay those of the theme the user picked.
    pub fn theme(&self, chosen: &Theme, use_background: bool) -> Theme {
        self.theme_on(chosen, use_background, 0.0)
    }

    /// The colours of the clouds that drift over [`theme`](Self::theme): the
    /// cover's other hues on a lighter background.
    pub fn clouds(&self, chosen: &Theme, use_background: bool) -> Theme {
        let [a, b, c] = self.accents;
        let accents = if a == b {
            // One hue only: use its neighbours on the colour wheel.
            let turned = |by: f32| Tint {
                hue: a.hue + by.to_radians(),
                ..a
            };
            [turned(50.0), turned(75.0), turned(25.0)]
        } else {
            [b, if c == a { b } else { c }, a]
        };
        // The hue farthest from the background's, so the two tell apart.
        let far = |t: &&Tint| hue_distance(t.hue, self.base.hue);
        let base = accents.iter().max_by(|x, y| far(x).total_cmp(&far(y))).unwrap();
        Palette { base: *base, accents }.theme_on(chosen, use_background, 0.11)
    }

    /// `lift`: how much lighter than usual the backgrounds are.
    fn theme_on(&self, chosen: &Theme, use_background: bool, lift: f32) -> Theme {
        let base = self.base;
        let tinted = |l: f32, max: f32| oklch(l + lift, (base.chroma * 0.6).min(max + lift * 0.4), base.hue);
        let bg = tinted(0.19, 0.04);
        let selected_bg = tinted(0.36, 0.08);
        let text = |l: f32, max: f32, on: Srgb| readable(l, (base.chroma * 0.4).min(max), base.hue, on, 4.5);
        // Pale covers get a little help; greys stay grey.
        let accent = |i: usize, l: f32, min: f32| {
            let t = self.accents[i];
            let c = if t.chroma == 0.0 {
                0.0
            } else {
                (t.chroma * 1.15).clamp(0.07, 0.17)
            };
            readable(l, c, t.hue, bg, min)
        };
        let rgb = |c: Srgb| Color::Rgb(c.0, c.1, c.2);
        // Rising lightness, so covers with one hue still give a gradient.
        let gradient = [accent(0, 0.62, 3.0), accent(1, 0.74, 3.0), accent(2, 0.87, 3.0)];
        let fg = text(0.91, 0.02, bg);
        let mut t = chosen.clone().with_gradients(gradient);
        t.main_bg = if use_background { rgb(bg) } else { Color::Reset };
        t.main_fg = rgb(fg);
        t.title = rgb(text(0.97, 0.01, bg));
        t.hi_fg = rgb(accent(0, 0.76, 4.5));
        t.selected_bg = rgb(selected_bg);
        t.selected_fg = rgb(text(0.96, 0.03, selected_bg));
        t.inactive_fg = rgb(readable(0.58, (base.chroma * 0.4).min(0.04), base.hue, bg, 3.0));
        t.graph_text = rgb(text(0.80, 0.03, bg));
        t.meter_bg = rgb(tinted(0.33, 0.05));
        t.div_line = rgb(tinted(0.36, 0.05));
        t.box_viz = rgb(accent(0, 0.62, 3.0));
        t.box_player = rgb(accent(1, 0.62, 3.0));
        t.box_controls = rgb(accent(2, 0.62, 3.0));
        t.accent = rgb(accent(1, 0.76, 4.5));
        t.error = rgb(readable(0.66, 0.19, 25f32.to_radians(), bg, 4.5));
        t.logo_text = rgb(text(0.97, 0.01, bg));
        t.effect_fg = rgb(fg);
        t.effect_alt = rgb(accent(0, 0.76, 4.5));
        t
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgb, RgbImage};

    fn solid(c: [u8; 3]) -> DynamicImage {
        DynamicImage::ImageRgb8(RgbImage::from_pixel(300, 300, Rgb(c)))
    }

    /// Left part `a`, right part `b`, split at `at` of the width.
    fn split(a: [u8; 3], b: [u8; 3], at: f32) -> DynamicImage {
        DynamicImage::ImageRgb8(RgbImage::from_fn(300, 300, |x, _| {
            Rgb(if (x as f32) < 300.0 * at { a } else { b })
        }))
    }

    fn covers() -> Vec<DynamicImage> {
        let mut v: Vec<_> = [
            [220, 20, 30],
            [250, 230, 40],
            [20, 40, 230],
            [20, 200, 60],
            [255, 255, 255],
            [0, 0, 0],
            [128, 128, 128],
            [240, 200, 210],
        ]
        .map(solid)
        .into();
        v.push(split([230, 60, 20], [20, 90, 200], 0.5));
        v.push(split([10, 10, 14], [250, 240, 60], 0.9));
        v
    }

    fn rgb(c: Color) -> Srgb {
        match c {
            Color::Rgb(r, g, b) => (r, g, b),
            other => panic!("{other:?} is not a full colour"),
        }
    }

    #[test]
    fn every_cover_gives_a_dark_readable_theme() {
        let chosen = Theme::builtin_default(true);
        // On their own, under the drifting clouds, and at the clouds' edges.
        let each = covers().into_iter().enumerate().flat_map(|(i, img)| {
            let p = Palette::from_image(&img);
            let (t, clouds) = (p.theme(&chosen, true), p.clouds(&chosen, true));
            let gap = oklab(rgb(clouds.main_bg))[0] - oklab(rgb(t.main_bg))[0];
            assert!(gap > 0.08, "cover {i}: the clouds don't show");
            [0.0, 0.25, 0.5, 0.75, 1.0].map(|at| (format!("{i} at {at}"), Theme::blend(&t, &clouds, at)))
        });
        for (i, t) in each {
            let bg = rgb(t.main_bg);
            assert!(oklab(bg)[0] < 0.33, "cover {i}: background isn't dark");
            for (what, c, on, min) in [
                ("text", t.main_fg, bg, 4.5),
                ("title", t.title, bg, 4.5),
                ("keys", t.hi_fg, bg, 4.5),
                ("labels", t.graph_text, bg, 4.5),
                ("accent", t.accent, bg, 4.5),
                ("error", t.error, bg, 4.5),
                ("selection", t.selected_fg, rgb(t.selected_bg), 4.5),
                ("dim", t.inactive_fg, bg, 3.0),
                ("box", t.box_viz, bg, 3.0),
                ("bars low", t.viz_color(0.0), bg, 3.0),
                ("bars mid", t.viz_color(0.5), bg, 3.0),
                ("bars high", t.viz_color(1.0), bg, 3.0),
                ("progress", t.progress_color(0.0), bg, 3.0),
            ] {
                let got = contrast(rgb(c), on);
                assert!(got >= min, "cover {i}: {what} has contrast {got:.2}, wants {min}");
            }
        }
    }

    #[test]
    fn colours_come_from_the_cover() {
        let hue = |c: Color| {
            let [_, a, b] = oklab(rgb(c));
            b.atan2(a)
        };
        let chosen = Theme::builtin_default(true);
        for c in [[220, 20, 30], [20, 40, 230], [20, 200, 60]] {
            let t = Palette::from_image(&solid(c)).theme(&chosen, true);
            let want = hue(Color::Rgb(c[0], c[1], c[2]));
            assert!(hue_distance(hue(t.hi_fg), want) < 0.2, "{c:?} gave {:?}", t.hi_fg);
            assert_ne!(t.viz_color(0.0), t.viz_color(1.0), "one hue still gives a gradient");
        }
        // Two hues: both are used.
        let p = Palette::from_image(&split([230, 60, 20], [20, 90, 200], 0.5));
        assert!(hue_distance(p.accents[0].hue, p.accents[1].hue) > 1.0);
        // Greys stay grey.
        for c in [[255, 255, 255], [0, 0, 0], [128, 128, 128]] {
            let (r, g, b) = rgb(Palette::from_image(&solid(c)).theme(&chosen, true).hi_fg);
            assert!(r.abs_diff(g) < 3 && g.abs_diff(b) < 3, "{c:?} gave a colour");
        }
    }

    #[test]
    fn same_cover_same_palette_and_transparent_background_kept() {
        let img = split([230, 60, 20], [20, 90, 200], 0.4);
        let p = Palette::from_image(&img);
        assert_eq!(p, Palette::from_image(&img));
        let mut chosen = Theme::builtin("matrix", true).unwrap();
        chosen.name = "mine".into();
        let t = p.theme(&chosen, false);
        assert_eq!(t.main_bg, Color::Reset);
        assert_eq!(t.name, "mine");
        assert!(t.effects.rain, "the chosen theme's effects stay");
    }

    #[test]
    fn oklab_round_trips_and_blends_end_exactly() {
        for c in [(0, 0, 0), (255, 255, 255), (12, 200, 99), (181, 64, 64)] {
            assert_eq!(srgb(oklab(c)), c);
        }
        let (a, b) = ((200, 10, 10), (10, 10, 200));
        assert_eq!(mix_rgb(a, b, 0.0), a);
        assert_eq!(mix_rgb(a, b, 1.0), b);
        assert_eq!(mix(Color::Reset, Color::Rgb(1, 2, 3), 0.4), Color::Reset);
        assert_eq!(mix(Color::Reset, Color::Rgb(1, 2, 3), 0.6), Color::Rgb(1, 2, 3));
    }
}
