//! btop-compatible theme loading.
//!
//! pova reads btop's `.theme` files directly (`theme[key]="#rrggbb"`), so every
//! btop theme works unchanged. btop keys are mapped onto pova's UI roles; a few
//! optional pova-only keys (`viz_start`, `viz_mid`, `viz_end`, `progress_*`,
//! `logo_start`, `logo_mid`, `logo_end`, `logo_text`, `error`) can override
//! the mapping or theme the parts btop has no key for.
//!
//! Built in: btop's Default, the four Catppuccin flavours, and pova's own
//! (Akatsuki, Christmas, Synthwave, Matrix, Sakura, Deep sea).

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use ratatui::style::Color;

use crate::cover::{mix, mix_rgb};

/// A colour that may be "unset" (use the terminal default).
pub type Rgb = Option<(u8, u8, u8)>;

#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    pub name: String,
    pub main_bg: Color,
    pub main_fg: Color,
    pub title: Color,
    pub hi_fg: Color,
    pub selected_bg: Color,
    pub selected_fg: Color,
    pub inactive_fg: Color,
    pub graph_text: Color,
    pub meter_bg: Color,
    pub div_line: Color,
    pub box_viz: Color,
    pub box_player: Color,
    pub box_controls: Color,
    pub accent: Color,
    /// Error box and "Yes, delete" button.
    pub error: Color,
    /// Letters of the logo in the Esc menu.
    pub logo_text: Color,
    viz: [Rgb; 3],
    progress: [Rgb; 3],
    /// Logo / Esc menu gradient (pova's violet -> pink by default).
    logo: [Rgb; 3],
    /// Animated touches in the visualizer box (`theme[effect]`).
    pub effects: Effects,
    /// Snow, and embers as they start (`effect_fg`).
    pub effect_fg: Color,
    /// The second snow colour, and embers as they fade (`effect_alt`).
    pub effect_alt: Color,
}

/// Themes compiled into pova: (name, btop theme file). A theme file of the
/// same name in a themes folder takes precedence.
const BUILTIN: [(&str, &str); 17] = [
    ("Default", DEFAULT_THEME),
    (
        "catppuccin_frappe",
        include_str!("../assets/themes/catppuccin_frappe.theme"),
    ),
    (
        "catppuccin_latte",
        include_str!("../assets/themes/catppuccin_latte.theme"),
    ),
    (
        "catppuccin_macchiato",
        include_str!("../assets/themes/catppuccin_macchiato.theme"),
    ),
    (
        "catppuccin_mocha",
        include_str!("../assets/themes/catppuccin_mocha.theme"),
    ),
    ("akatsuki", include_str!("../assets/themes/akatsuki.theme")),
    ("akatsuki_ash", include_str!("../assets/themes/akatsuki_ash.theme")),
    ("akatsuki_dawn", include_str!("../assets/themes/akatsuki_dawn.theme")),
    ("akatsuki_blood", include_str!("../assets/themes/akatsuki_blood.theme")),
    (
        "christmas_classic",
        include_str!("../assets/themes/christmas_classic.theme"),
    ),
    (
        "christmas_candy_cane",
        include_str!("../assets/themes/christmas_candy_cane.theme"),
    ),
    (
        "christmas_frost",
        include_str!("../assets/themes/christmas_frost.theme"),
    ),
    (
        "christmas_fireplace",
        include_str!("../assets/themes/christmas_fireplace.theme"),
    ),
    ("synthwave", include_str!("../assets/themes/synthwave.theme")),
    ("matrix", include_str!("../assets/themes/matrix.theme")),
    ("sakura", include_str!("../assets/themes/sakura.theme")),
    ("deep_sea", include_str!("../assets/themes/deep_sea.theme")),
];

/// pova's own colours for the parts btop themes don't cover.
const LOGO: [(u8, u8, u8); 3] = [(0x6b, 0x1f, 0xfc), (0xa8, 0x1e, 0xf1), (0xff, 0x00, 0x7f)];
const LOGO_TEXT: (u8, u8, u8) = (0xf4, 0xf2, 0xff);
const ERROR: (u8, u8, u8) = (0xe0, 0x50, 0x50);

/// btop's built-in "Default" theme.
const DEFAULT_THEME: &str = r##"
theme[main_bg]="#00"
theme[main_fg]="#cc"
theme[title]="#ee"
theme[hi_fg]="#b54040"
theme[selected_bg]="#6a2f2f"
theme[selected_fg]="#ee"
theme[inactive_fg]="#40"
theme[graph_text]="#60"
theme[meter_bg]="#40"
theme[proc_misc]="#0de756"
theme[cpu_box]="#556d59"
theme[mem_box]="#6c6c4b"
theme[net_box]="#5c588d"
theme[proc_box]="#805252"
theme[div_line]="#30"
theme[cpu_start]="#77ca9b"
theme[cpu_mid]="#cbc06c"
theme[cpu_end]="#dc4c4c"
theme[download_start]="#4f43a3"
theme[download_mid]="#b0a9de"
theme[download_end]="#f0eff8"
"##;

/// Parse a btop colour value.
///
/// Accepted forms: `#rrggbb`, `#gg` (greyscale), `r g b` (decimal), or empty
/// (terminal default). Returns `None` for malformed values.
pub fn parse_color(value: &str) -> Option<Rgb> {
    let v = value.trim();
    if v.is_empty() {
        return Some(None);
    }
    if let Some(hex) = v.strip_prefix('#') {
        let byte = |s: &str| u8::from_str_radix(s, 16).ok();
        return match hex.len() {
            2 => byte(hex).map(|g| Some((g, g, g))),
            6 => Some(Some((byte(&hex[0..2])?, byte(&hex[2..4])?, byte(&hex[4..6])?))),
            _ => None,
        };
    }
    let parts: Vec<u8> = v
        .split_whitespace()
        .map(|p| p.parse::<u8>().ok())
        .collect::<Option<Vec<_>>>()?;
    match parts.as_slice() {
        [r, g, b] => Some(Some((*r, *g, *b))),
        [g] => Some(Some((*g, *g, *g))),
        _ => None,
    }
}

/// The `theme[key]="value"` lines of a btop theme file, as (key, value).
fn theme_lines(contents: &str) -> impl Iterator<Item = (&str, &str)> {
    contents.lines().filter_map(|line| {
        let line = line.trim();
        if line.starts_with('#') || !line.starts_with("theme[") {
            return None;
        }
        let close = line.find(']')?;
        let key = line[6..close].trim();
        let eq = line[close..].find('=')?;
        let raw = line[close + eq + 1..].trim();
        let value = if let Some(rest) = raw.strip_prefix('"') {
            rest.split_once('"').map_or(rest, |(v, _)| v)
        } else if let Some(rest) = raw.strip_prefix('\'') {
            rest.split_once('\'').map_or(rest, |(v, _)| v)
        } else {
            raw.split_once(" #").map_or(raw, |(v, _)| v).trim()
        };
        Some((key, value))
    })
}

/// Parse the colours of a btop theme file.
pub fn parse_theme_file(contents: &str) -> HashMap<String, Rgb> {
    theme_lines(contents)
        .filter_map(|(k, v)| parse_color(v).map(|c| (k.to_string(), c)))
        .collect()
}

/// Animated touches a theme can ask for in the visualizer box, from the
/// pova-only key `theme[effect]="snow"` (btop ignores it).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Effects {
    /// Snow falling.
    pub snow: bool,
    /// Sparks rising from a fire.
    pub embers: bool,
    /// Green glyph streams falling (Matrix).
    pub rain: bool,
    /// Cherry blossom petals drifting down.
    pub petals: bool,
    /// Bubbles rising.
    pub bubbles: bool,
}

impl Effects {
    pub fn parse(contents: &str) -> Effects {
        let mut e = Effects::default();
        for (_, value) in theme_lines(contents).filter(|(k, _)| *k == "effect") {
            for word in value.split([' ', ',']).map(str::trim) {
                match word.to_ascii_lowercase().as_str() {
                    "snow" => e.snow = true,
                    "embers" => e.embers = true,
                    "rain" => e.rain = true,
                    "petals" => e.petals = true,
                    "bubbles" => e.bubbles = true,
                    _ => {}
                }
            }
        }
        e
    }

    pub fn any(self) -> bool {
        self.snow || self.embers || self.rain || self.petals || self.bubbles
    }
}

fn to_color(c: Rgb) -> Color {
    match c {
        Some((r, g, b)) => Color::Rgb(r, g, b),
        None => Color::Reset,
    }
}

fn lerp(a: (u8, u8, u8), b: (u8, u8, u8), t: f32) -> (u8, u8, u8) {
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    (f(a.0, b.0), f(a.1, b.1), f(a.2, b.2))
}

fn gradient(stops: &[Rgb; 3], fallback: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    match stops {
        [Some(s), Some(m), Some(e)] => {
            let c = if t < 0.5 {
                lerp(*s, *m, t * 2.0)
            } else {
                lerp(*m, *e, (t - 0.5) * 2.0)
            };
            Color::Rgb(c.0, c.1, c.2)
        }
        [Some(s), None, Some(e)] => {
            let c = lerp(*s, *e, t);
            Color::Rgb(c.0, c.1, c.2)
        }
        [Some(s), _, _] => Color::Rgb(s.0, s.1, s.2),
        _ => fallback,
    }
}

impl Theme {
    pub fn from_map(name: &str, user: &HashMap<String, Rgb>, use_background: bool) -> Theme {
        let base = parse_theme_file(DEFAULT_THEME);
        let get = |k: &str| -> Rgb { user.get(k).copied().or_else(|| base.get(k).copied()).flatten() };
        // pova-only keys fall back to btop keys.
        let first = |keys: &[&str]| -> Rgb { keys.iter().find_map(|k| user.get(*k).copied().flatten()) };
        let viz = [
            first(&["viz_start", "cpu_start"]).or_else(|| get("cpu_start")),
            first(&["viz_mid", "cpu_mid"]).or_else(|| {
                if user.contains_key("viz_start") || user.contains_key("cpu_start") {
                    None
                } else {
                    get("cpu_mid")
                }
            }),
            first(&["viz_end", "cpu_end"]).or_else(|| get("cpu_end")),
        ];
        let progress = [
            first(&["progress_start", "download_start", "proc_misc"]).or_else(|| get("download_start")),
            first(&["progress_mid", "download_mid"]).or_else(|| {
                if user.contains_key("progress_start") || user.contains_key("download_start") {
                    None
                } else {
                    get("download_mid")
                }
            }),
            first(&["progress_end", "download_end"]).or_else(|| get("download_end")),
        ];
        let main_bg = if use_background {
            to_color(get("main_bg"))
        } else {
            Color::Reset
        };
        let own = |k: &str, default: (u8, u8, u8)| user.get(k).copied().flatten().unwrap_or(default);
        let logo = [
            Some(own("logo_start", LOGO[0])),
            Some(own("logo_mid", LOGO[1])),
            Some(own("logo_end", LOGO[2])),
        ];
        let main_fg = get("main_fg");
        let effect = |k: &str, default: Rgb| to_color(user.get(k).copied().flatten().or(default));
        Theme {
            name: name.to_string(),
            effects: Effects::default(),
            effect_fg: effect("effect_fg", main_fg),
            effect_alt: effect("effect_alt", get("hi_fg")),
            error: to_color(Some(own("error", ERROR))),
            logo_text: to_color(Some(own("logo_text", LOGO_TEXT))),
            logo,
            main_bg,
            main_fg: to_color(main_fg),
            title: to_color(get("title")),
            hi_fg: to_color(get("hi_fg")),
            selected_bg: to_color(get("selected_bg")),
            selected_fg: to_color(get("selected_fg")),
            inactive_fg: to_color(get("inactive_fg")),
            graph_text: to_color(get("graph_text")),
            meter_bg: to_color(get("meter_bg")),
            div_line: to_color(get("div_line")),
            box_viz: to_color(get("cpu_box")),
            box_player: to_color(get("proc_box")),
            box_controls: to_color(get("mem_box")),
            accent: to_color(first(&["proc_misc"]).or_else(|| get("proc_misc"))),
            viz,
            progress,
        }
    }

    /// A theme from the text of its file: colours plus effects.
    pub fn from_text(name: &str, text: &str, use_background: bool) -> Theme {
        let mut t = Theme::from_map(name, &parse_theme_file(text), use_background);
        t.effects = Effects::parse(text);
        t
    }

    pub fn builtin_default(use_background: bool) -> Theme {
        Theme::from_map("Default", &HashMap::new(), use_background)
    }

    /// A theme compiled into pova, by name (case-insensitive).
    pub fn builtin(name: &str, use_background: bool) -> Option<Theme> {
        BUILTIN
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
            .map(|(n, text)| Theme::from_text(n, text, use_background))
    }

    /// The same theme with one gradient for the visualizer, progress bar and logo.
    pub fn with_gradients(mut self, stops: [(u8, u8, u8); 3]) -> Theme {
        let stops = stops.map(Some);
        (self.viz, self.progress, self.logo) = (stops, stops, stops);
        self
    }

    /// The colours on the way from `a` to `b` (`t` from 0 to 1). The name and
    /// effects are `b`'s.
    pub fn blend(a: &Theme, b: &Theme, t: f32) -> Theme {
        let c = |f: fn(&Theme) -> Color| mix(f(a), f(b), t);
        // Gradients may leave stops out, so blend what they look like.
        let g = |f: fn(&Theme, f32) -> Color| {
            [0.0, 0.5, 1.0].map(|at| match mix(f(a, at), f(b, at), t) {
                Color::Rgb(r, g, b) => Some((r, g, b)),
                _ => None,
            })
        };
        Theme {
            name: b.name.clone(),
            effects: b.effects,
            main_bg: c(|t| t.main_bg),
            main_fg: c(|t| t.main_fg),
            title: c(|t| t.title),
            hi_fg: c(|t| t.hi_fg),
            selected_bg: c(|t| t.selected_bg),
            selected_fg: c(|t| t.selected_fg),
            inactive_fg: c(|t| t.inactive_fg),
            graph_text: c(|t| t.graph_text),
            meter_bg: c(|t| t.meter_bg),
            div_line: c(|t| t.div_line),
            box_viz: c(|t| t.box_viz),
            box_player: c(|t| t.box_player),
            box_controls: c(|t| t.box_controls),
            accent: c(|t| t.accent),
            error: c(|t| t.error),
            logo_text: c(|t| t.logo_text),
            effect_fg: c(|t| t.effect_fg),
            effect_alt: c(|t| t.effect_alt),
            viz: g(Theme::viz_color),
            progress: g(Theme::progress_color),
            logo: g(Theme::logo_color),
        }
    }

    /// The theme with its gradients swayed towards their neighbouring colours,
    /// `phase` radians into the drift. Unchanged at 0 and every full turn.
    pub fn drifted(&self, phase: f32) -> Theme {
        let amount = 0.55 * (0.5 - 0.5 * phase.cos());
        let sway = |s: [Rgb; 3]| match s {
            [Some(a), Some(b), Some(c)] => [
                Some(mix_rgb(a, b, amount)),
                Some(mix_rgb(b, c, amount)),
                Some(mix_rgb(c, a, amount)),
            ],
            other => other,
        };
        Theme {
            viz: sway(self.viz),
            progress: sway(self.progress),
            logo: sway(self.logo),
            ..self.clone()
        }
    }

    /// Logo / Esc menu gradient colour at `t` (0 = start, 1 = end).
    pub fn logo_color(&self, t: f32) -> Color {
        gradient(&self.logo, self.hi_fg, t)
    }

    pub fn load(path: &Path, use_background: bool) -> anyhow::Result<Theme> {
        let contents = std::fs::read_to_string(path)?;
        let name = path.file_stem().and_then(|s| s.to_str()).unwrap_or("theme");
        Ok(Theme::from_text(name, &contents, use_background))
    }

    /// Visualizer gradient colour at height fraction `t` (0 = bottom, 1 = top).
    pub fn viz_color(&self, t: f32) -> Color {
        gradient(&self.viz, self.main_fg, t)
    }

    /// Progress-bar gradient colour at position `t` (0 = left, 1 = right).
    pub fn progress_color(&self, t: f32) -> Color {
        gradient(&self.progress, self.hi_fg, t)
    }
}

/// Black or white, whichever reads better on `bg` (for text on a coloured
/// highlight, so light themes like Catppuccin Latte stay readable).
pub fn text_on(bg: Color) -> Color {
    match bg {
        Color::Rgb(r, g, b) if 0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32 > 150.0 => {
            Color::Rgb(0x11, 0x11, 0x1b)
        }
        _ => Color::Rgb(0xff, 0xff, 0xff),
    }
}

/// Directories searched for `.theme` files, highest priority first.
pub fn theme_dirs(config_dir: &Path) -> Vec<PathBuf> {
    let mut dirs = vec![config_dir.join("themes")];
    if let Some(home) = std::env::var_os("HOME") {
        dirs.push(PathBuf::from(home).join(".config/btop/themes"));
    }
    dirs.push(PathBuf::from("/usr/local/share/btop/themes"));
    dirs.push(PathBuf::from("/usr/share/btop/themes"));
    dirs
}

/// All available themes: (name, path). "Default" (built in) is always first.
pub fn list_themes(config_dir: &Path) -> Vec<(String, Option<PathBuf>)> {
    let mut seen = std::collections::HashSet::new();
    let mut found: Vec<(String, Option<PathBuf>)> = Vec::new();
    for dir in theme_dirs(config_dir) {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        let mut files: Vec<PathBuf> = entries
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|e| e == "theme"))
            .collect();
        files.sort();
        for path in files {
            let Some(name) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            if seen.insert(name.to_string()) {
                found.push((name.to_string(), Some(path)));
            }
        }
    }
    for (name, _) in BUILTIN.iter().skip(1) {
        if seen.insert(name.to_string()) {
            found.push((name.to_string(), None));
        }
    }
    found.sort_by_key(|(n, _)| n.to_lowercase());
    found.insert(0, ("Default".to_string(), None));
    found
}

/// Resolve a theme by name, falling back to the built-in default.
pub fn load_named(config_dir: &Path, name: &str, use_background: bool) -> Theme {
    if !name.eq_ignore_ascii_case("default") {
        for (n, path) in list_themes(config_dir) {
            if n.eq_ignore_ascii_case(name)
                && let Some(path) = path
            {
                match Theme::load(&path, use_background) {
                    Ok(t) => return t,
                    Err(e) => tracing::warn!("failed to load theme {}: {e}", path.display()),
                }
            }
        }
        if let Some(t) = Theme::builtin(name, use_background) {
            return t;
        }
        tracing::warn!("theme {name:?} not found, using Default");
    }
    Theme::builtin_default(use_background)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catppuccin_flavours_are_built_in_and_theme_every_part() {
        let dir = crate::app::test_paths().config_dir;
        // Listed even with no theme files at all (a user's own copy may be
        // listed instead on machines that have Catppuccin for btop).
        let names: Vec<String> = list_themes(&dir).into_iter().map(|(n, _)| n).collect();
        for flavour in ["frappe", "latte", "macchiato", "mocha"] {
            let name = format!("catppuccin_{flavour}");
            assert!(names.contains(&name), "{name} missing from {names:?}");
        }
        assert_eq!(names[0], "Default", "Default stays first");
        let mocha = Theme::builtin("catppuccin_mocha", true).unwrap();
        assert_eq!(mocha.main_bg, Color::Rgb(0x1e, 0x1e, 0x2e)); // Base
        assert_eq!(mocha.error, Color::Rgb(0xf3, 0x8b, 0xa8)); // Red
        assert_eq!(mocha.logo_color(0.0), Color::Rgb(0xcb, 0xa6, 0xf7)); // Mauve
        assert_eq!(mocha.logo_text, Color::Rgb(0xcd, 0xd6, 0xf4)); // Text
        let latte = Theme::builtin("Catppuccin_Latte", true).unwrap();
        assert_eq!(
            latte.logo_text,
            Color::Rgb(0x4c, 0x4f, 0x69),
            "dark letters on the light flavour"
        );
    }

    #[test]
    fn a_theme_file_overrides_the_built_in_copy() {
        let dir = crate::app::test_paths().config_dir;
        std::fs::create_dir_all(dir.join("themes")).unwrap();
        std::fs::write(
            dir.join("themes/catppuccin_mocha.theme"),
            "theme[main_bg]=\"#123456\"\n",
        )
        .unwrap();
        let listed = list_themes(&dir);
        let mocha = listed.iter().find(|(n, _)| n == "catppuccin_mocha").unwrap();
        assert!(mocha.1.is_some(), "the user's file is listed, not the built-in");
        assert_eq!(
            load_named(&dir, "catppuccin_mocha", true).main_bg,
            Color::Rgb(0x12, 0x34, 0x56)
        );
    }

    #[test]
    fn default_keeps_povas_own_colours_and_text_stays_readable() {
        let d = Theme::builtin_default(true);
        assert_eq!(d.error, Color::Rgb(0xe0, 0x50, 0x50));
        assert_eq!(d.logo_color(1.0), Color::Rgb(0xff, 0x00, 0x7f));
        assert_eq!(text_on(Color::Rgb(0xf5, 0xc2, 0xe7)), Color::Rgb(0x11, 0x11, 0x1b));
        assert_eq!(text_on(Color::Rgb(0x6b, 0x1f, 0xfc)), Color::Rgb(0xff, 0xff, 0xff));
    }

    #[test]
    fn blend_starts_and_ends_on_the_themes() {
        for (a, b) in [("Default", "matrix"), ("catppuccin_latte", "synthwave")] {
            let (a, b) = (Theme::builtin(a, true).unwrap(), Theme::builtin(b, true).unwrap());
            for (t, want) in [(0.0, &a), (1.0, &b)] {
                let got = Theme::blend(&a, &b, t);
                assert_eq!((got.main_bg, got.hi_fg), (want.main_bg, want.hi_fg));
                for at in [0.0, 0.5, 1.0] {
                    assert_eq!(got.viz_color(at), want.viz_color(at));
                    assert_eq!(got.progress_color(at), want.progress_color(at));
                }
            }
            assert_eq!(b.drifted(0.0).viz_color(0.5), b.viz_color(0.5));
            assert_ne!(b.drifted(std::f32::consts::PI).viz_color(0.5), b.viz_color(0.5));
        }
    }

    #[test]
    fn effects_come_from_the_theme_file() {
        let e = Effects::parse("theme[effect]=\"snow, embers\"\ntheme[main_bg]=\"#000000\"");
        assert!(e.snow && e.embers);
        assert!(!Effects::parse("theme[effect]=\"crows\"").any());
        for (name, want) in [
            ("akatsuki", Effects::default()),
            (
                "christmas_frost",
                Effects {
                    snow: true,
                    ..Default::default()
                },
            ),
            (
                "christmas_fireplace",
                Effects {
                    embers: true,
                    ..Default::default()
                },
            ),
        ] {
            assert_eq!(Theme::builtin(name, true).unwrap().effects, want, "{name}");
        }
        // Effect keys aren't colours btop or pova would trip over.
        assert!(!parse_theme_file("theme[effect]=\"snow\"").contains_key("effect"));
    }

    #[test]
    fn new_themes_are_built_in_and_listed() {
        let dir = crate::app::test_paths().config_dir;
        let names: Vec<String> = list_themes(&dir).into_iter().map(|(n, _)| n).collect();
        for n in [
            "akatsuki",
            "akatsuki_ash",
            "akatsuki_dawn",
            "akatsuki_blood",
            "christmas_classic",
            "christmas_candy_cane",
            "christmas_frost",
            "christmas_fireplace",
            "synthwave",
            "matrix",
            "sakura",
            "deep_sea",
        ] {
            assert!(names.iter().any(|x| x == n), "{n} missing");
            let t = Theme::builtin(n, true).unwrap();
            assert!(matches!(t.main_bg, Color::Rgb(..)), "{n}");
            assert_eq!(t.effects.any(), !n.starts_with("akatsuki") && n != "synthwave", "{n}");
        }
    }

    #[test]
    fn parses_color_forms() {
        assert_eq!(parse_color("#ff8000"), Some(Some((255, 128, 0))));
        assert_eq!(parse_color("#40"), Some(Some((64, 64, 64))));
        assert_eq!(parse_color("10 20 30"), Some(Some((10, 20, 30))));
        assert_eq!(parse_color(""), Some(None));
        assert_eq!(parse_color("#12345"), None);
        assert_eq!(parse_color("nope"), None);
    }

    #[test]
    fn parses_theme_lines() {
        let m =
            parse_theme_file("# c\ntheme[main_bg]=\"#282a36\" # inline comment\ntheme[ title ] = \"#f8f8f2\"\njunk\n");
        assert_eq!(m.get("main_bg"), Some(&Some((0x28, 0x2a, 0x36))));
        assert_eq!(m.get("title"), Some(&Some((0xf8, 0xf8, 0xf2))));
    }

    #[test]
    fn custom_two_stop_pova_gradient_ignores_default_mid() {
        let m = parse_theme_file("theme[viz_start]=\"#000000\"\ntheme[viz_end]=\"#ffffff\"\n");
        let t = Theme::from_map("custom", &m, true);
        assert_eq!(t.viz_color(0.5), Color::Rgb(0x80, 0x80, 0x80));
    }

    #[test]
    fn gradient_endpoints() {
        let t = Theme::builtin_default(true);
        assert_eq!(t.viz_color(0.0), Color::Rgb(0x77, 0xca, 0x9b));
        assert_eq!(t.viz_color(0.5), Color::Rgb(0xcb, 0xc0, 0x6c));
        assert_eq!(t.viz_color(1.0), Color::Rgb(0xdc, 0x4c, 0x4c));
    }

    /// Every theme shipped with btop must parse and map to concrete colours.
    #[test]
    fn all_btop_themes_parse() {
        let dirs = [
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../btop/themes"),
            PathBuf::from("/usr/share/btop/themes"),
        ];
        let mut count = 0;
        for dir in dirs.iter().filter(|d| d.is_dir()) {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.extension().is_none_or(|e| e != "theme") {
                    continue;
                }
                let map = parse_theme_file(&std::fs::read_to_string(&path).unwrap());
                assert!(map.contains_key("main_fg"), "{} has no main_fg", path.display());
                let theme = Theme::load(&path, true).unwrap();
                assert_ne!(theme.main_fg, Color::Reset, "{}", path.display());
                assert!(matches!(theme.viz_color(0.3), Color::Rgb(..)), "{}", path.display());
                count += 1;
            }
        }
        if dirs.iter().any(|d| d.is_dir()) {
            assert!(count > 10, "only {count} themes found");
        }
    }
}
