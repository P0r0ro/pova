//! User configuration (`~/.config/pova/config.toml`) and persisted UI state
//! (`~/.local/state/pova/state.toml`, so we never clobber the user's comments).

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use anyhow::Context;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug)]
pub struct Paths {
    pub config_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub state_dir: PathBuf,
    pub runtime_dir: PathBuf,
}

impl Paths {
    pub fn new() -> anyhow::Result<Paths> {
        let dirs = directories::ProjectDirs::from("", "", "pova").context("no home directory")?;
        let state_dir = dirs.state_dir().unwrap_or_else(|| dirs.data_local_dir()).to_path_buf();
        let runtime_dir = dirs
            .runtime_dir()
            .map(Path::to_path_buf)
            .unwrap_or_else(std::env::temp_dir);
        let p = Paths {
            config_dir: dirs.config_dir().to_path_buf(),
            cache_dir: dirs.cache_dir().to_path_buf(),
            state_dir,
            runtime_dir,
        };
        for d in [&p.config_dir, &p.cache_dir, &p.state_dir, &p.runtime_dir] {
            std::fs::create_dir_all(d).with_context(|| format!("creating {}", d.display()))?;
        }
        std::fs::create_dir_all(p.cache_dir.join("art"))?;
        Ok(p)
    }

    pub fn config_file(&self) -> PathBuf {
        self.config_dir.join("config.toml")
    }
    pub fn cookie_file(&self) -> PathBuf {
        self.config_dir.join("cookie.txt")
    }
    pub fn state_file(&self) -> PathBuf {
        self.state_dir.join("state.toml")
    }
    /// The queue and position from the last run (`resume`).
    pub fn session_file(&self) -> PathBuf {
        self.state_dir.join("session.json")
    }
}

/// How songs change over (the Esc menu's "Crossfade").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Crossfade {
    /// Straight from one song to the next (gapless).
    #[default]
    Off,
    /// Fade the end of each song out and the next one in, inside pova's mpv.
    Smooth,
    /// Real overlap: the old song fades out while the next fades in. Runs a
    /// second mpv for a few seconds at each song change (more memory).
    Overlap,
}

impl Crossfade {
    pub fn label(self) -> &'static str {
        match self {
            Crossfade::Off => "off",
            Crossfade::Smooth => "smooth",
            Crossfade::Overlap => "overlap (more memory)",
        }
    }

    pub fn next(self) -> Crossfade {
        match self {
            Crossfade::Off => Crossfade::Smooth,
            Crossfade::Smooth => Crossfade::Overlap,
            Crossfade::Overlap => Crossfade::Off,
        }
    }

    pub fn prev(self) -> Crossfade {
        self.next().next()
    }
}

/// How cover colours change from one song to the next.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CoverChange {
    /// Everything glides to the new colours together.
    #[default]
    Fade,
    /// The new colours spread out from the album art.
    Ripple,
    /// A fade, and clouds of the cover's other colours float over the screen
    /// while music plays.
    Drift,
}

impl CoverChange {
    pub fn label(self) -> &'static str {
        match self {
            CoverChange::Fade => "fade",
            CoverChange::Ripple => "ripple",
            CoverChange::Drift => "drift",
        }
    }

    pub fn next(self) -> CoverChange {
        match self {
            CoverChange::Fade => CoverChange::Ripple,
            CoverChange::Ripple => CoverChange::Drift,
            CoverChange::Drift => CoverChange::Fade,
        }
    }

    pub fn prev(self) -> CoverChange {
        self.next().next()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VizMode {
    #[default]
    Bars,
    Mirror,
    Mono,
    Wave,
}

impl VizMode {
    pub fn next(self) -> VizMode {
        match self {
            VizMode::Bars => VizMode::Mirror,
            VizMode::Mirror => VizMode::Mono,
            VizMode::Mono => VizMode::Wave,
            VizMode::Wave => VizMode::Bars,
        }
    }
    pub fn prev(self) -> VizMode {
        match self {
            VizMode::Bars => VizMode::Wave,
            VizMode::Mirror => VizMode::Bars,
            VizMode::Mono => VizMode::Mirror,
            VizMode::Wave => VizMode::Mono,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            VizMode::Bars => "bars",
            VizMode::Mirror => "mirror",
            VizMode::Mono => "mono",
            VizMode::Wave => "wave",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VizSource {
    /// Only mpv's own PipeWire stream (other apps are ignored).
    #[default]
    Mpv,
    /// Whatever plays on the default output (like plain cava).
    System,
}

/// Who lays out right-to-left text (Arabic, Persian, Hebrew lyrics).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RtlText {
    /// The terminal if it's known to do it (kitty, Konsole, VTE), else pova.
    #[default]
    Auto,
    /// Leave the text as it is; the terminal orders it.
    Terminal,
    /// pova joins the letters and orders the text right to left.
    Pova,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct VizConfig {
    pub mode: VizMode,
    pub source: VizSource,
    pub bar_width: u16,
    pub bar_spacing: u16,
    /// 0..1, cava's `noise_reduction`: higher = smoother/slower.
    pub noise_reduction: f64,
    pub framerate: u32,
    pub low_cut_off: u32,
    pub high_cut_off: u32,
    pub sample_rate: u32,
}

impl Default for VizConfig {
    fn default() -> Self {
        VizConfig {
            mode: VizMode::Bars,
            source: VizSource::Mpv,
            bar_width: 2,
            bar_spacing: 1,
            noise_reduction: 0.77,
            framerate: 60,
            low_cut_off: 50,
            high_cut_off: 10000,
            sample_rate: 44100,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Theme name (file stem of a btop `.theme` file) or "Default".
    pub theme: String,
    /// Paint the theme's `main_bg`. false = keep the terminal background (transparency).
    pub theme_background: bool,
    pub rounded_corners: bool,
    /// Initial volume, 0-100.
    pub volume: u8,
    /// Append a radio of similar songs when the queue runs out.
    pub autoplay: bool,
    /// Render album art (kitty graphics protocol / halfblocks fallback).
    pub album_art: bool,
    /// "auto" (query capable terminals, else halfblocks), "kitty", "sixel",
    /// "iterm2" or "halfblocks".
    pub image_protocol: String,
    /// Extra arguments passed to mpv.
    pub mpv_args: Vec<String>,
    /// Restore the queue and playback position from the last run (paused).
    pub resume: bool,
    /// Even out loudness between songs (mpv's loudnorm filter).
    pub normalize_loudness: bool,
    /// Desktop notification with the cover art when the song changes.
    pub notifications: bool,
    /// Media controls (MPRIS): desktop media widgets, media keys, playerctl.
    pub media_controls: bool,
    /// Song changes: off, smooth (fade out / in) or overlap (true crossfade).
    pub crossfade: Crossfade,
    /// Right-to-left lyrics: laid out by the terminal or by pova.
    pub rtl_text: RtlText,
    /// Show how long pova has been signed in, next to "signed in".
    pub show_signin_age: bool,
    /// Animated touches some themes have (snow, sparks, rain, petals, bubbles).
    pub theme_effects: bool,
    /// Take all colours from the current song's album art instead of the theme.
    pub cover_colors: bool,
    /// How cover colours change between songs: `fade`, `ripple` or `drift`.
    pub cover_change: CoverChange,
    /// Action name -> key(s), e.g. `next = ["N", "ctrl+right"]`.
    pub keys: HashMap<String, Vec<String>>,
    pub viz: VizConfig,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            theme: "Default".into(),
            theme_background: true,
            rounded_corners: true,
            volume: 70,
            autoplay: true,
            album_art: true,
            image_protocol: "auto".into(),
            mpv_args: Vec::new(),
            resume: true,
            normalize_loudness: true,
            notifications: false,
            media_controls: true,
            crossfade: Crossfade::Off,
            rtl_text: RtlText::Auto,
            show_signin_age: true,
            theme_effects: true,
            cover_colors: false,
            cover_change: CoverChange::Fade,
            keys: HashMap::new(),
            viz: VizConfig::default(),
        }
    }
}

impl Config {
    pub fn load(path: &Path) -> anyhow::Result<Config> {
        if !path.exists() {
            let cfg = Config::default();
            // Write a starter file so users can discover the options.
            if let Ok(text) = toml::to_string_pretty(&cfg) {
                let _ = std::fs::write(path, format!("# pova configuration\n\n{text}"));
            }
            return Ok(cfg);
        }
        let text = std::fs::read_to_string(path)?;
        toml::from_str(&text).with_context(|| format!("parsing {}", path.display()))
    }
}

/// The play queue and position, saved on quit and on every track change so
/// pova can pick up where it left off.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Session {
    pub tracks: Vec<crate::model::Track>,
    pub current: Option<usize>,
    /// Seconds into the current track.
    pub position: f64,
    pub shuffle: bool,
    /// "off", "all" or "one".
    pub repeat: String,
}

impl Session {
    pub fn load(path: &Path) -> Option<Session> {
        let text = std::fs::read_to_string(path).ok()?;
        match serde_json::from_str::<Session>(&text) {
            Ok(s) if !s.tracks.is_empty() => Some(s),
            Ok(_) => None,
            Err(e) => {
                tracing::warn!("ignoring unreadable {}: {e}", path.display());
                None
            }
        }
    }
    pub fn save(&self, path: &Path) {
        if self.tracks.is_empty() {
            let _ = std::fs::remove_file(path);
            return;
        }
        // Write then rename, so a crash mid-write can't leave a broken file.
        let tmp = path.with_extension("json.tmp");
        let res = serde_json::to_vec(self)
            .map_err(std::io::Error::other)
            .and_then(|bytes| std::fs::write(&tmp, bytes))
            .and_then(|()| std::fs::rename(&tmp, path));
        if let Err(e) = res {
            tracing::warn!("saving session: {e}");
        }
    }
}

/// UI state remembered between runs.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    pub theme: Option<String>,
    pub volume: Option<u8>,
    pub viz_mode: Option<VizMode>,
    pub show_viz: Option<bool>,
    pub show_player: Option<bool>,
    pub show_controls: Option<bool>,
    pub autoplay: Option<bool>,
    pub album_art: Option<bool>,
    pub normalize_loudness: Option<bool>,
    pub notifications: Option<bool>,
    pub media_controls: Option<bool>,
    pub crossfade: Option<Crossfade>,
    pub show_signin_age: Option<bool>,
    pub theme_effects: Option<bool>,
    pub cover_colors: Option<bool>,
    pub cover_change: Option<CoverChange>,
    /// The stale yt-dlp version pova last warned about, so it says so once.
    pub ytdlp_noticed: Option<String>,
    /// The pova version that last ran, so "what's new" shows once per update.
    pub last_version: Option<String>,
}

impl State {
    pub fn load(path: &Path) -> State {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|t| toml::from_str(&t).ok())
            .unwrap_or_default()
    }
    pub fn save(&self, path: &Path) {
        if let Ok(text) = toml::to_string_pretty(self)
            && let Err(e) = std::fs::write(path, text)
        {
            tracing::warn!("saving state: {e}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Session;
    use crate::model::Track;

    #[test]
    fn session_round_trips_and_empty_removes_file() {
        let dir = std::env::temp_dir().join(format!("pova-session-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("session.json");
        let track = Track {
            video_id: "abc".into(),
            title: "Fine Again".into(),
            artists: "Seether".into(),
            album: None,
            album_id: None,
            duration: Some(243.0),
            thumbnail: None,
            liked: Some(true),
        };
        let s = Session {
            tracks: vec![track],
            current: Some(0),
            position: 133.5,
            shuffle: true,
            repeat: "one".into(),
        };
        s.save(&path);
        assert_eq!(Session::load(&path), Some(s));
        Session::default().save(&path);
        assert!(!path.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
