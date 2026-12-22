# Keys

pova uses btop's idea of keys: one keystroke per thing, with the important
letters highlighted in the borders. Press `?` inside pova for the full list,
including any keys you've remapped.

| Key | Does | Key | Does |
|---|---|---|---|
| `space` | play / pause | `n` `q` `l` `/` `b` | now playing, queue, lyrics, search, library |
| `←` `→` | seek 5 s | `tab` / `shift+tab` | next / previous tab |
| `H` `L` | seek 30 s | `1` `2` `3` | show / hide the three boxes |
| `<` `>` or `P` `N` | previous / next track | `j` `k` `↑` `↓` `g` `G` | move around lists |
| `+` `-` `m` | volume, mute | `enter` | play or open the selection |
| `S` `R` | shuffle, repeat (off / all / one) | `a` / `A` | add to queue / play next |
| `f` | like or unlike the current song | `r` | start a radio from the selection; on the playing song it keeps playing and only what's next is replaced |
| `F` | dislike the current song and skip it | | |
| `p` | add the selected (or playing) song to one of your playlists, or a new one | `d` in Library | remove the selected song from your open playlist |
| `D` in Library | delete the selected or open playlist (asks yes / no first, starts on no) | | |
| `v` | change visualizer mode | `d`, `J` `K`, `C` | queue: remove, move, clear |
| `t` | theme picker (live preview) | `[` `]` | change search filter / library section |
| `T` | cover colours: take the colours from the album art, on / off | `ctrl+t` | how they change: fade, ripple or drift |
| `esc` | back, or the menu | `c` | jump to the playing track |
| `Q` | quit | `F5` | reload the current list |
| `z` | sleep timer | `x` | playback speed |

**In the search box:** type, and suggestions appear underneath. `↑` `↓` pick
one, `→` accepts the dimmed completion, `tab` changes the filter (Songs,
Videos, Albums, Artists, Playlists), `enter` searches. `ctrl+w` deletes the
word before the cursor and `ctrl+u` everything before it.

**Sleep timer and playback speed.** `z` and `x` open a small strip at the
bottom of the player box (box 2) with the choices in a row. `←` or `→` picks,
`enter` sets it, and `esc` (or the same key again) closes it without a
change; a click on a choice sets it too. The sleep timer stops the music after
15, 30, 45, 60 or 90 minutes, or at the end of the current song: the volume
eases down over the last ten seconds, pova pauses, and the volume is back to
normal for next time. Playback speed goes from 0.5× to 2× and keeps voices at
their natural pitch. While either is in use, the Now Playing line shows it
(`☾ 23m`, `1.5×`). Both last until you quit pova.

**The Esc menu.** Like btop, pressing `esc` when there's nothing to go back
from opens a menu with the pova logo drawn in block characters, in the logo's
own violet-to-pink gradient. From it you pick a theme, turn cover colours on
and choose how they change, change the visualizer mode, and turn autoplay, album art, even loudness, song-change
notifications, media controls, theme effects and the sign-in age on and
off, and pick the crossfade. Your choices are saved.

The mouse works too: click tabs, buttons, list rows and the progress bar, and
scroll through lists. Click or scroll the volume bar to set the volume, click
`vol` or the percentage to mute, and click the `v <mode>` badge on the
visualizer to switch modes. In the Lyrics tab, click a line of synced lyrics
to jump to that part of the song, backwards or forwards. In the help, theme and Esc menu popups the mouse
wheel scrolls, `g` / `G` jump to the top / bottom, and in the Esc menu `←` / `→`
change a setting backwards / forwards.

To remap keys, see [configuration.md](configuration.md).

Back to the [README](../README.md).
