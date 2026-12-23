<p align="center">
  <img src="assets/logo.png" alt="pova" width="620">
</p>

<p align="center">
  <b>YouTube Music, a cava visualizer, and btop's sense of style, in one terminal window.</b><br>
  Written in Rust. Built for people who would rather <code>alt-tab</code> to a terminal than to a browser tab.
</p>

<p align="center">
  <a href="https://github.com/ratatui/awesome-ratatui#music-and-audio"><img src="https://awesome.re/mentioned-badge.svg" alt="Mentioned in Awesome Ratatui"></a>
  <a href="https://appimage.github.io/pova/"><img src="https://img.shields.io/badge/AppImage-listed%20in%20the%20catalog-1d9bd1" alt="Listed in the AppImage catalog"></a>
</p>

<p align="center">
  <a href="https://github.com/P0r0ro/pova/releases/latest"><img src="https://img.shields.io/github/v/release/P0r0ro/pova" alt="Latest release"></a>
  <a href="https://crates.io/crates/pova"><img src="https://img.shields.io/crates/v/pova" alt="crates.io version"></a>
  <a href="https://crates.io/crates/pova"><img src="https://img.shields.io/crates/d/pova?label=crates.io%20downloads" alt="crates.io downloads"></a>
  <a href="https://copr.fedorainfracloud.org/coprs/p0r0ro/pova/"><img src="https://copr.fedorainfracloud.org/coprs/p0r0ro/pova/package/pova/status_image/last_build.png" alt="Fedora COPR build"></a>
  <a href="https://github.com/P0r0ro/pova/actions/workflows/ci.yml"><img src="https://github.com/P0r0ro/pova/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/P0r0ro/pova" alt="MIT license"></a>
  <a href="https://ratatui.rs/"><img src="https://ratatui.rs/built-with-ratatui/badge.svg" alt="Built With Ratatui"></a>
</p>

---

## So what is this

You like your music. You like your terminal. You like watching bars jump.
Until now that meant three programs: a browser tab with YouTube Music in it,
`cava` in one pane, and some regret.

**pova** is all of that in one place. It looks like btop, it plays YouTube
Music, and its visualizer is a real port of cava that listens to *pova's own
audio* and nothing else. Your Discord notification sounds are not music, and
pova knows that.

### New in 1.6: cover colours

Press `T` and pova takes its colours from the album art, changing with every
song. `ctrl+t` picks how: a fade, a ripple spreading out from the cover, or
soft drifting clouds. It's off until you turn it on.

<p align="center">
  <img src="assets/gifs/cover-colours.webp" alt="pova changing all its colours to match each album cover while skipping between Boston, Iron Maiden, Metallica, Black Sabbath and Pink Floyd" width="900">
</p>

### The 40-second tour

<p align="center">
  <a href="assets/pova-launch.mp4">
    <img src="assets/pova-tour.webp" alt="The 40-second pova tour, hosted by the pova cat: search, queue, lyrics, themes and likes" width="720">
  </a><br>
  <sub><a href="assets/pova-launch.mp4">Watch it with sound (MP4)</a> · music: Sascha Ende, ende.app (CC BY 4.0)</sub>
</p>

<p align="center">
  <img src="assets/screenshot.png" alt="pova playing Ugly (Acoustic) by The Exies: mirror visualizer on the left, album art and the song on the right" width="900">
</p>

## Install

pova runs on Linux with PipeWire. It was built on Fedora KDE with kitty, and
kitty shows real album art (other terminals get a blocky version).

| Method | Best for | Installs mpv, yt-dlp and the PipeWire tools for you |
|---|---|---|
| [Fedora COPR](#fedora-copr) | Fedora: one command, updates with your system | yes |
| [apt repository](#debian-and-ubuntu-apt) | Debian, Ubuntu, Linux Mint, Pop!_OS: updates with your system | yes |
| [`.rpm` package](#fedora-rpm) | Fedora and other dnf-based distros, without adding a repository | yes |
| [`.deb` package](#debian-and-ubuntu-deb) | apt-based distros, without adding a repository | yes |
| [AppImage](#appimage) | any distro, nothing to install | no |
| [Prebuilt binary](#prebuilt-binary) | any distro, a single file in your `PATH` | no |
| [crates.io](#from-cratesio-or-source) | Rust users, other CPU architectures | no |

Every file is on the [latest release](https://github.com/P0r0ro/pova/releases/latest)
page, with a `.sha256` checksum next to it. The commands below use version 1.7.0.

**Coming soon:** the Arch AUR package (`yay -S pova-bin`). It's built and
tested, and waits on an account.

### Fedora (COPR)

The easiest way on Fedora: add pova's [COPR repository](https://copr.fedorainfracloud.org/coprs/p0r0ro/pova/)
once, and from then on pova updates along with the rest of your system. `dnf`
pulls in mpv, yt-dlp and pipewire-utils, and pova shows up in your app menu.

```sh
sudo dnf copr enable p0r0ro/pova
sudo dnf install pova
```

Built for Fedora 43, 44, 45 and rawhide.

### Debian and Ubuntu (apt)

Add pova's apt repository once, and from then on pova updates with
`sudo apt upgrade` like everything else. `apt` pulls in mpv, yt-dlp and
pipewire-bin, and pova shows up in your app menu. Works on Debian, Ubuntu,
Linux Mint, Pop!_OS and other apt-based distros.

```sh
sudo install -d -m 0755 /etc/apt/keyrings
curl -fsSL https://p0r0ro.github.io/pova/apt/pova.gpg | sudo tee /etc/apt/keyrings/pova.gpg > /dev/null
echo "deb [signed-by=/etc/apt/keyrings/pova.gpg] https://p0r0ro.github.io/pova/apt stable main" | sudo tee /etc/apt/sources.list.d/pova.list
sudo apt update && sudo apt install pova
```

The repository holds the same `.deb` as the release page, signed with pova's
own key.

### Fedora (.rpm)

`dnf` installs pova and pulls in mpv, yt-dlp and pipewire-utils from Fedora's
own repositories. pova also shows up in your app menu.

```sh
sudo dnf install https://github.com/P0r0ro/pova/releases/download/v1.7.0/pova-1.7.0-1.x86_64.rpm
```

### Debian and Ubuntu (.deb)

`apt` installs pova and pulls in mpv, yt-dlp and pipewire-bin. pova also shows
up in your app menu.

```sh
curl -LO https://github.com/P0r0ro/pova/releases/download/v1.7.0/pova_1.7.0-1_amd64.deb
sudo apt install ./pova_1.7.0-1_amd64.deb
```

On older releases such as Ubuntu 22.04, the distro's yt-dlp is often too old
for YouTube. If songs won't start, see [Songs won't play](#songs-wont-play).

### AppImage

One file that runs on any distro. You install pova's helpers yourself
([see below](#the-helpers-pova-needs)). It is also listed in the
[AppImage catalog](https://appimage.github.io/pova/).

```sh
curl -LO https://github.com/P0r0ro/pova/releases/download/v1.7.0/pova-v1.7.0-x86_64.AppImage
chmod +x pova-v1.7.0-x86_64.AppImage
./pova-v1.7.0-x86_64.AppImage
```

### Prebuilt binary

A plain binary plus the sign-in helper. You install pova's helpers yourself
([see below](#the-helpers-pova-needs)).

```sh
curl -LO https://github.com/P0r0ro/pova/releases/download/v1.7.0/pova-v1.7.0-x86_64-linux.tar.gz
tar xzf pova-v1.7.0-x86_64-linux.tar.gz
install -Dm755 pova-v1.7.0-x86_64-linux/pova ~/.local/bin/pova
```

### From crates.io or source

Needs a Rust toolchain from <https://rustup.rs>. pova is
[on crates.io](https://crates.io/crates/pova):

```sh
cargo install pova
```

Or build straight from GitHub:

```sh
cargo install --git https://github.com/P0r0ro/pova --tag v1.7.0
```

### The helpers pova needs

The `.rpm` and `.deb` install these for you. For the other methods:

```sh
sudo dnf install mpv yt-dlp pipewire-utils nodejs        # Fedora
sudo apt install mpv yt-dlp pipewire-bin nodejs          # Debian, Ubuntu
sudo pacman -S mpv yt-dlp pipewire-audio nodejs          # Arch
```

| Program | What pova uses it for |
|---|---|
| `mpv` | playing the audio, with no window |
| `yt-dlp` | turning a YouTube Music link into an audio stream |
| `nodejs` or `deno` | lets yt-dlp solve YouTube's JavaScript challenge |
| `pw-record`, `pw-dump` (PipeWire tools) | capturing pova's audio for the visualizer |
| `btop` (optional) | about 40 extra themes |

### Songs won't play

Almost always, the cause is an old yt-dlp. YouTube changes its site every few
weeks, and yt-dlp ships a fix within days, but distributions can take weeks or
months to package it. Until then, some songs fail with "no audio or video data
played" or get skipped, which looks like pova is broken.

That's why pova checks how old your yt-dlp is when it starts (its version is
its release date). If it's more than 90 days old, the point where yt-dlp itself
warns that it's out of date, pova tells you once, and mentions it again
whenever a song fails to play. (pova hides yt-dlp's own warnings, so you
wouldn't see that one otherwise.)

To get a current yt-dlp without waiting for your distribution:

```sh
pipx install yt-dlp     # installs into ~/.local/bin, ahead of the system copy
pipx upgrade yt-dlp     # later, to stay current
yt-dlp --version        # check which one you now have
```

When your distribution catches up, `pipx uninstall yt-dlp` takes you back to
its copy. Arch and other rolling distributions usually ship a current yt-dlp,
so there a normal system update is enough.

If songs still fail:

- Install `nodejs` or `deno`. yt-dlp needs one of them for YouTube's
  JavaScript challenge.
- **"Sign in to confirm you're not a bot"** in `~/.cache/pova/pova.log` means
  YouTube is challenging requests from your connection. It happens more often
  on VPNs and shared networks. pova retries each song another way first, so
  you'll usually just notice a slower start. If it happens all the time, try
  without the VPN or wait a while. Signing in to pova doesn't change this:
  yt-dlp doesn't use pova's login.
- If a current yt-dlp doesn't help, check
  [yt-dlp's issues](https://github.com/yt-dlp/yt-dlp/issues): when YouTube
  breaks something, it's usually reported there within hours.

### Play something

```sh
pova                                   # then press / and search
pova --play "seether fine again"       # or straight from the shell
```

## What you can do

### Search from your terminal

Press `/`, start typing, and suggestions drop down under the box. Spelling
is optional: type `call me when your sober` and pova still finds Evanescence,
the same way YouTube Music's own "did you mean" would. `tab` switches between
Songs, Videos, Albums, Artists and Playlists; `enter` plays.

<p align="center"><img src="assets/gifs/search.webp" alt="typing call me when your sober, and pova finding and playing Call Me When You're Sober by Evanescence" width="900"></p>

### Queue things up

`A` plays the selected song next, `a` adds it to the end. In the queue (`q`),
`J` and `K` move songs up and down, `d` removes them. When the queue runs out,
autoplay keeps going with a radio of similar songs, like the website does.

<p align="center"><img src="assets/gifs/queue.gif" alt="adding songs from search to the queue and reordering them" width="900"></p>

### Move between songs

`N` and `P` skip forward and back, `←` `→` seek 5 seconds, `H` `L` seek 30.
pova looks up the next songs while the current one plays, so skipping is
near-instant, and the next track is preloaded so albums play gaplessly.

<p align="center"><img src="assets/gifs/skip.webp" alt="skipping between songs with new album art and the visualizer following along" width="900"></p>

### Live lyrics

Press `l`. Time-synced lyrics from LRCLIB scroll and highlight as the song
plays. If LRCLIB has nothing, pova asks YouTube Music. If *nobody* has
lyrics, you get the cat. (See below. Be nice to the cat.)

<p align="center"><img src="assets/gifs/lyrics.gif" alt="synced lyrics of Fine Again highlighting line by line" width="900"></p>

### Like songs

Press `f` to like or unlike what's playing. Songs you've already liked show a
♥ everywhere: in Now Playing, the queue and search results. `F` dislikes the
song and skips it, which also steers your radio and autoplay away from it.
This needs you to sign in once (next section).

<p align="center"><img src="assets/gifs/like.webp" alt="pressing f to like Fine Again, a heart appears" width="900"></p>

### And also

- **Four visualizer modes** (`v`): stereo bars, mirror, mono and a waveform.
- **Every btop theme** (`t`): pova reads btop's `.theme` files as they are, with a live preview. Built in: the four Catppuccin flavours, four Akatsuki themes, four Christmas themes, Synthwave, Matrix, Sakura and Deep sea, some with a little animation (snow, sparks, green rain, petals, bubbles).
- **The Esc menu**: btop-style, with the pova logo drawn in block characters, for themes, the visualizer, autoplay and album art.
- **Your library** (`b`): your playlists, liked songs and history once you're signed in.
- **Your playlists** (`p`): add the song you're on to one of your playlists or a new one, take songs out with `d`, and delete a playlist with `D` (it asks first).
- **Even loudness**: every song plays at about the same volume, so a quiet acoustic track doesn't follow a loud one at half the level. On by default; switch it in the `esc` menu.
- **Song-change notifications**: a desktop popup with the cover art when the song changes. Off by default; turn it on in the `esc` menu.
- **Up next**: Now Playing shows which song comes after this one.
- **Media keys and your desktop's media widget**: KDE, GNOME, Cinnamon, XFCE and the rest show what's playing, with play / pause, next, previous and seeking; so do media keys, the lock screen, KDE Connect and `playerctl`.
- **Sleep timer** (`z`) and **playback speed** (`x`): stop after 15 to 90 minutes or at the end of the song, with a gentle fade; play from 0.5× to 2× with natural-sounding voices.
- **Crossfade**: off, a smooth fade between songs, or a real overlap like a DJ, in the `esc` menu.
- **Picks up where you left off**: quit and come back to the same queue, paused at the same second.
- **What's new**: after an update, a box shows what changed. Once, then it leaves you alone.
- **Control it from anywhere**: `pova next`, `pova add <song>`, `pova status` and more, for keyboard shortcuts and status bars. See [docs/remote-control.md](docs/remote-control.md).
- **Mouse support**: click tabs, buttons, list rows, the progress bar and the volume bar, and scroll anywhere.

Press `?` in pova for every key, or read [docs/keys.md](docs/keys.md).

## Signing in

Search, playback, radio and lyrics work without an account. To like songs and
see your library, open the **Library** tab (`b`), make sure you're signed in at
`https://music.youtube.com` (click or press `o` to open it), and pick your
browser profile (including individual Brave, Chrome, and Firefox profiles). If
that profile isn't signed in yet, pova opens `music.youtube.com` in it and
finishes signing in automatically once you log in with Google.

Prefer the command line?

```sh
pova login                             # auto-detects your browser
pova login chrome                      # or firefox, chromium, brave, edge, vivaldi, opera
pova logout                            # sign out
```

pova reads only your `youtube.com` cookies via `yt-dlp`, saves them in
`~/.config/pova/cookie.txt` (mode `600`, readable only by you), and then
opens pova. If pova is already running, it signs in right away with no
restart. Treat `cookie.txt` like a password. See
[docs/signing-in.md](docs/signing-in.md) for browser profiles and manual paste.

## Meet the cat

<p align="center">
  <img src="assets/mascot-sad-cat.png" alt="the pova cat, sad, next to a muted music note" width="420">
</p>

This is pova's mascot. It lives in the Lyrics tab and appears only when a
song has no lyrics anywhere: not on LRCLIB, not on YouTube Music, nowhere. It's
not angry. It's just disappointed. Mostly it shows up for instrumentals,
obscure uploads and "Me at the zoo".

## If you like pova

<p align="center">
  <a href="https://github.com/P0r0ro/pova"><img src="assets/mascot-star.gif" alt="the pova cat hugging a pink heart" width="160"></a>
</p>

<p align="center">
  pova is a one-person project, and a star is how other people find it.<br>
  If it earned a spot in your terminal, starring the repo helps more than you'd think<br>
  and means a lot to the person who built it. It also keeps the cat from being sad.
</p>

<p align="center">
  <a href="https://github.com/P0r0ro/pova"><img src="https://img.shields.io/github/stars/P0r0ro/pova?style=social" alt="Star pova on GitHub"></a>
</p>

<p align="center">
  <a href="https://star-history.com/#P0r0ro/pova&Date">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=P0r0ro/pova&type=Date&theme=dark">
      <img src="https://api.star-history.com/svg?repos=P0r0ro/pova&type=Date" alt="pova star history" width="600">
    </picture>
  </a>
</p>

## More

- [docs/keys.md](docs/keys.md): every key
- [docs/configuration.md](docs/configuration.md): the config file, themes, remapping keys
- [docs/signing-in.md](docs/signing-in.md): signing in, step by step
- [docs/remote-control.md](docs/remote-control.md): `pova next`, `pova add`, `pova status` for shortcuts and status bars
- [docs/how-it-works.md](docs/how-it-works.md): how pova works inside, and its known limits
- [docs/development.md](docs/development.md): building, tests, CI and releasing
- [CONTRIBUTING.md](CONTRIBUTING.md): how to send a change

## Credits

pova stands on the shoulders of
[mpv](https://mpv.io),
[yt-dlp](https://github.com/yt-dlp/yt-dlp),
[cava](https://github.com/karlstav/cava) (its visualizer is ported from cava's `cavacore`),
[btop](https://github.com/aristocratos/btop) for the look and the themes,
[ytmapi-rs](https://github.com/nick42d/youtui),
[LRCLIB](https://lrclib.net),
[ratatui](https://ratatui.rs) and
[ratatui-image](https://github.com/benjajaja/ratatui-image).

## License

MIT, see [LICENSE](LICENSE). The parts ported from cava and ratatui-image keep
their own MIT notices in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
