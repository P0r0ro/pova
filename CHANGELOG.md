# Changelog

## Unreleased

- **The "what's new" box ends with a link to pova's GitHub page**, for anyone who
  wants to leave a star.

## 1.7.0 — see what's new after every update

- **A "what's new" box after updates.** The first time you start pova after
  updating, a box shows what changed, including any versions you skipped.
  `esc` closes it, and it doesn't come back until the next update.
- **Fixed: missing album art in kitty.** If the song changed while the `esc`
  menu or another box covered the cover's corner, the new cover never appeared.
  While paused or loading, a new cover could also stay blank for a while.

## 1.6.0 — colours from the album art

- **Cover colours.** pova can take all its colours from the album art of the
  song that's playing, on a dark background tinted to match. It's off by
  default: press `T` (or use "Cover colours" in the `esc` menu) to turn it on,
  and again to go back to your theme.
- **Three ways for the colours to change**, on `ctrl+t` or "Colour change" in
  the `esc` menu: `fade` glides from one cover's colours to the next, `ripple`
  spreads them out from the album art, and `drift` adds soft clouds of the
  cover's other colours that float over the screen while music plays.
- **Fixed: the visualizer could stop until you restarted pova**, for example
  after a song failed to play or a Bluetooth headset switched modes. It could
  also end up listening to the microphone, which puts Bluetooth headsets in
  call mode. It now never uses the microphone, and reconnects by itself within
  a few seconds.

## 1.5.2 — a heads-up when yt-dlp is out of date

- **pova tells you when yt-dlp is out of date.** YouTube changes often, and an
  old yt-dlp is the most common reason songs fail to play, but distributions
  can be months behind. If yours is more than 90 days old (when yt-dlp itself
  would warn), pova says so once at startup and adds a hint whenever a song
  fails. The README has a new "Songs won't play" section with how to get a
  current yt-dlp and what else to try.

## 1.5.1 — works signed out in the EU

- **Fixed: nothing worked signed out in the EU, UK and EEA.** YouTube sent
  pova's first request to its cookie-consent page, so search and playback
  failed until you signed in. pova now answers it the way yt-dlp does, with
  the "reject all" choice, so there's nothing to click.

## 1.5.0 — twelve new themes, with snow, sparks, rain, petals and bubbles

- **New themes.** Four Akatsuki themes (`akatsuki`, `akatsuki_ash`,
  `akatsuki_dawn`, `akatsuki_blood`) and four Christmas themes
  (`christmas_classic`, `christmas_candy_cane`, `christmas_frost`,
  `christmas_fireplace`), plus `synthwave`, `matrix`, `sakura` and
  `deep_sea`, all built in. Press `t` to try them.
- **Theme effects.** Themes can now animate the visualizer box: snow falls
  and fireplace sparks rise in the Christmas themes, green rain falls in
  Matrix, petals drift in Sakura and bubbles rise in Deep sea. They stay
  behind the bars.
  Turn them off with "Theme effects" in the `esc` menu. Your own themes can
  use them too with `theme[effect]="snow"` (see docs/configuration.md).

## 1.4.0 — sign-in age, login opens pova, click a lyric to jump

- **Sign-in age.** The corner of the player box now shows how long pova has
  been signed in, like `● signed in [1d 5h]`. Turn it off with "Sign-in age"
  in the `esc` menu or `show_signin_age = false`.
- **`pova login` opens pova** once you're signed in. If pova is already
  running, it only renews the login, and the running pova picks it up.
- **Click a lyric to jump there.** With synced lyrics, clicking a line in the
  Lyrics tab seeks the song to that line, backwards or forwards.

## 1.3.1 — Arabic lyrics fix

- **Fixed: Arabic lyrics scrambled in kitty, Konsole and GNOME Terminal.**
  These terminals lay out right-to-left text themselves, and 1.3.0 reordered
  it a second time, so every word came out backwards. pova now leaves the
  text alone there and only lays it out itself in terminals that don't
  (Alacritty, foot, xterm). A new `rtl_text` setting overrides the choice.

## 1.3.0 — media controls, sleep timer, playback speed, crossfade

- **Media controls.** pova now appears as a media player on your desktop:
  the media widget in KDE's panel, GNOME's top bar, Cinnamon, XFCE and
  others, plus media keys, the lock screen, KDE Connect, waybar and
  `playerctl`. Play / pause, next, previous, seeking, volume, shuffle and
  repeat all work, with the song's title, artist, album and cover. It's built
  in (no extra program, no new process) and on by default; turn it off with
  "Media controls" in the `esc` menu.
- **mpv-mpris is no longer needed** or suggested by the packages. If you
  have it, pova keeps it out of its own mpv so you don't see pova twice. If
  your package manager installed it only for pova, `sudo apt autoremove` or
  `sudo dnf autoremove` will offer to remove it.
- **Sleep timer** (`z`): pause after 15 to 90 minutes, or at the end of the
  current song. The volume eases down over the last ten seconds first, and
  is back to normal when you press play again. The time left shows on the
  Now Playing line.
- **Playback speed** (`x`): 0.5× to 2×, with voices kept at their natural
  pitch. Desktop media widgets follow the speed too.
- **Crossfade**, in the `esc` menu: `smooth` fades each song's end out and
  the next one in (no extra cost), `overlap` plays the end of one song over
  the start of the next, like a DJ. Overlap starts a second mpv for a few
  seconds at each song change, about 60 to 100 MB more memory while it runs;
  the menu says so. Off by default. The fades need mpv 0.38 or newer
  (Ubuntu 24.04 still ships 0.37; there songs change without the fade).
- **Arabic, Persian and Hebrew lyrics read the right way.** Terminals draw
  text left to right, so right-to-left lyrics came out backwards with loose
  letters. pova now joins the letters and lays each line out right to left,
  wrapping long lines where a reader expects.
- **Clearer key hints.** Pairs of keys now read "[ or ]", "< or > track"
  and "← or → seek" instead of "[/]", "</>" and ",/.", which looked like a
  single odd key. In a narrow controls box, the less important hints are
  dropped instead of being cut off.

## 1.2.4 — queue refill fix, radio from the playing song

- **Fixed: nothing played after clearing the queue.** With autoplay on, `C`
  now keeps the current song and fetches fresh similar songs shortly before
  it ends, so the music carries on by itself. Autoplay in general now fetches
  the next songs a little before the last one ends.
- **`r` on the playing song** (Now Playing, or the queue with nothing
  selected) starts a radio without interrupting it: the song keeps playing
  and only the songs after it are replaced.

## 1.2.3 — sign in from inside pova

- **One-click browser profile sign-in and `pova login` / `pova logout`.** The
  Library tab now shows the `https://music.youtube.com` link right away along
  with every installed browser profile by name (including multiple Brave,
  Chrome, Chromium, Edge, Vivaldi, and Firefox profiles) instead of manual
  DevTools instructions. Picking a profile signs in immediately or opens
  `music.youtube.com` in that profile and polls until you finish signing in
  with Google. Also adds custom profile input (`p`), masked manual paste (`c`),
  `Sign in` / `Sign out` in the Esc menu, clickable login status in the player
  border, and `pova login` / `pova logout` CLI commands without `python3`.

## 1.2.2 — Catppuccin themes

- **Catppuccin, built in.** Latte, Frappé, Macchiato and Mocha are in the
  theme picker (`t`) with nothing to install, from catppuccin/btop.
- **Themes can now colour every part of pova**, including the Esc menu logo
  and highlight and the error box, with the new `logo_*` and `error` keys.
  Text on coloured highlights picks black or white for contrast, so light
  themes stay readable.

## 1.2.1 — apt repository, Liked songs fix

- **apt repository** for Debian, Ubuntu, Linux Mint and Pop!_OS: add it once
  and pova updates with `sudo apt upgrade`. It serves the same signed `.deb`
  as the release page. See the README for the four setup lines.
- **Fixed: Liked songs or a playlist failing with "Couldn't load".** One
  unusual entry (a video whose channel name has no channel link) made the
  whole list fail, and long lists could stop early. pova now reads such pages
  leniently, skipping only entries that can't be played, and retries a page
  that arrives cut off on a slow connection.

## 1.2.0 — even loudness, dislike, notifications

- **Even loudness between songs.** mpv's loudness filter evens out the
  volume from one song to the next. On by default (`normalize_loudness`).
- **Dislike.** `F` (or `pova dislike`) gives the current song a thumbs-down on
  YouTube Music and skips it, so radio and autoplay steer away from it.
- **Song-change notifications.** A desktop popup with the cover art when the
  song changes, replacing the previous one. Off by default (`notifications`);
  needs `notify-send` from libnotify.
- **Up next.** Now Playing shows the song that plays after the current one.
- **Two new switches in the Esc menu**, under Album art: Even loudness and
  Notifications. They change live and are remembered between runs.

## 1.1.2 — smoother first run, offline recovery

More fixes from [chrollo-03](https://github.com/chrollo-03) (#12, #14): clearer
help when something is missing on first launch, recovery after starting
offline, and a safer sign-in cookie.

- **Expanded startup preflight checks.** Detect `rpm-ostree` (atomic Fedora),
  `apt` (with `apt update`), `pacman`, `zypper`, `xbps-install`, `apk`,
  `emerge`, `eopkg`, and `nix`; catch common mistakes (forgot `chmod +x`,
  `~/.local/bin` not on `PATH`, Flatpak-only `mpv`, non-TTY stdin/stdout); and
  show a startup notice if PipeWire visualizer tools are missing.
- **Offline recovery & cookie hot-reload.** Starting pova while offline no
  longer permanently stops YouTube Music requests; pova reconnects on the next
  request once the network is back. Deleting `cookie.txt` signs out live,
  signing out clears stale `♥` likes, and `import-cookie.sh` now writes
  `cookie.txt` atomically with mode 600.
- **Corrupt album art recovery.** Album art is decoded before being cached
  atomically, and corrupt cached files are removed and re-downloaded instead of
  staying broken.
- **Fixes & polish.** Single-pass `pova status` template expansion (prevents
  track titles containing `{...}` from re-expanding) and accurate `{state}`
  while idle; clicking an error box closes it before any overlay underneath;
  removing a duplicate track from a playlist drops only one copy and playlist
  deletion matches with or without the `VL` prefix; `mpv < 0.38` compatible
  load when resuming at 0:00; horizontal scrolling for long search queries; and
  initial selection + paste support in the Add to Playlist overlay.

## 1.1.1 — community fixes

The first release with outside contributions: thanks to
[chrollo-03](https://github.com/chrollo-03) for the fixes and polish below (#1).

- **Mouse & overlay controls.** Click or scroll the volume bar in the Controls
  box to set volume, click the `vol` / `%` label to mute, and click the
  visualizer mode badge to switch modes. Overlays now support mouse scrolling
  and `g`/`G` navigation, and `←` cycles visualizer modes backwards in the Esc
  menu.
- **Search box word delete.** `Ctrl+W` deletes the previous word and `Ctrl+U`
  clears before the cursor.
- **Startup dependency check.** Refuse to start into a broken silent TUI when
  `mpv` or `yt-dlp` is missing, and print the exact install command for the
  detected package manager (`dnf`, `apt`, `pacman`, `zypper`).
- **Fixes.** Keep LRCLIB lyrics matches when a track has no duration (such as
  artist top songs), preserve stereo L/R alignment in PipeWire capture, prevent
  infinite retry loops on unplayable tracks, keep mpv startup errors visible,
  revert theme previews on mouse dismiss, ignore clicks on section headers, and
  fix `pova pause` / `pova play` while idle.

## 1.1.0 — pick up where you left off

- **Resume.** Quit pova and come back to the same queue, paused at the same
  second; press space to carry on. Turn it off with `resume = false`.
- **Playlists.** `p` adds the selected (or playing) song to one of your
  playlists, or to a new private one. `d` in the Library tab takes a song out
  of the playlist you have open, and `D` deletes a playlist after a yes / no
  question (No is the default, so a stray Enter is safe).
- **Control pova from anywhere.** `pova next`, `pova toggle`,
  `pova add <song>`, `pova volume +5`, `pova status -f '{artist} - {title}'`
  and more talk to the running pova, for keyboard shortcuts and status bars.
  See [docs/remote-control.md](docs/remote-control.md).
- **Errors you can read.** Errors now open in their own box with the whole
  message and what to do about it, instead of being cut off in the border.
- **Expired sign-ins are caught.** pova checks the login at startup and shows
  "signed out" (with how to fix it) instead of a false "signed in". After
  `pova-import-cookie`, it signs back in by itself, no restart needed.

## 1.0.1 — packages

- **.deb and .rpm packages.** `sudo dnf install ./pova-*.rpm` or
  `sudo apt install ./pova_*.deb` installs pova with mpv, yt-dlp and the
  PipeWire tools from your distro's repositories, and adds it to the app menu.
- **AppImage** for every release.
- The sign-in helper is installed as the `pova-import-cookie` command.
- Every package is test-installed on clean Fedora and Ubuntu systems before
  it's published.

## 1.0.0 — first release

pova plays YouTube Music in your terminal, looks like btop, and has a real
cava visualizer.

**Playing music**
- Search songs, videos, albums, artists and playlists, with suggestions as you
  type and typo correction ("call me when your sober" still finds it).
- Queue songs (play next or add to the end), reorder and remove them; autoplay
  keeps going with a radio of similar songs.
- Gapless playback, and songs start in about a third of a second because pova
  looks up the next ones ahead of time.
- Time-synced lyrics from LRCLIB, falling back to YouTube Music's lyrics.
- Sign in with one command (`scripts/import-cookie.sh`) for your library,
  liked songs, history and likes; songs you've liked show a ♥ everywhere.

**Looks**
- A Rust port of cava's `cavacore`, listening only to pova's own audio; four
  modes (bars, mirror, mono, wave).
- Real album art in kitty; a halfblock version elsewhere.
- Every btop theme, with a live picker, and a btop-style Esc menu.
- Mouse support.

**Under the hood**
- Clean shutdown: mpv and the audio capture always exit with pova.
- See [docs/how-it-works.md](docs/how-it-works.md) for the architecture and
  known limits.
