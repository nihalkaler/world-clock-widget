# World Clock Widget

[![Build](https://github.com/nihalkaler/world-clock-widget/actions/workflows/build.yml/badge.svg)](https://github.com/nihalkaler/world-clock-widget/actions/workflows/build.yml)
[![Latest release](https://img.shields.io/github/v/release/nihalkaler/world-clock-widget)](https://github.com/nihalkaler/world-clock-widget/releases/latest)
[![MIT licence](https://img.shields.io/github/license/nihalkaler/world-clock-widget)](LICENSE)

**Up to five world clocks on your Windows desktop, in one small exe.** Each clock shows the time, the day and date there, and how far ahead or behind it is from your own.

**[⬇ Download world-clock.exe](https://github.com/nihalkaler/world-clock-widget/releases/latest/download/world-clock.exe)** · Windows 10 and 11 · under 2 MB · no installer

![Five world clocks, each on the sky as it is in that city right now](docs/screenshot-daylight.png)

## Features

- **Up to 5 clocks**, each with the time, day and date, and the difference from your **master** clock (`+11h`, `−5h 30m`, `−17h · Yesterday`). Daylight saving is handled for you
- **Analog or digital**: six analog faces, or four digital layouts including a flip clock whose cards turn when the minute changes
- **Day and night faces**: a clock turns dark between 6pm and 6am in its own zone
- **Themes and colours**: Daylight (each clock on its city's sky right now), Dark, Light, Cyberpunk and Tactical, plus your own colours from the Windows colour picker
- **Any size from 1 to 100**, with a live-preview slider
- **Stays out of the way**: sits on the desktop behind your windows (or on top, if you like), lives in the tray, has no taskbar button and starts with Windows
- **Light on your PC**: one exe, no runtime. It redraws only the hands each second; faces and text are redrawn once a minute
- 12 or 24-hour time, sharp on high-DPI screens and across several monitors

![The flip clock turning over to a new minute](docs/flip.gif)

## Download and run

1. Download [`world-clock.exe`](https://github.com/nihalkaler/world-clock-widget/releases/latest/download/world-clock.exe) (or pick a version from [Releases](https://github.com/nihalkaler/world-clock-widget/releases)).
2. Put it somewhere permanent, for example `C:\Users\<you>\Apps\WorldClock\`, and double-click it.
3. Windows SmartScreen may warn that the app is unsigned the first time. Choose **More info → Run anyway**.

The widget appears in the top-right corner with your own time zone plus London, New York and Tokyo. A notification points you to the menu: **right-click the clocks, or click the tray icon**, for every option. It starts with Windows from then on; untick **Start with Windows** in the menu to stop that.

## Build it yourself

Needs [Rust](https://rustup.rs):

```powershell
git clone https://github.com/nihalkaler/world-clock-widget
cd world-clock-widget
cargo build --release
.\target\release\world-clock.exe
```

## Make it yours

**Analog or digital.** Right-click → **Clock type** → **Analog** (the default) or **Digital**. Digital clocks have four layouts under **Digital layout**:

| Layout | Looks like |
| --- | --- |
| Flip clock | Split-flap cards for the hours and minutes. When a number changes, the top flap folds down and the new one drops into place. A thin bar under the cards fills up over each minute |
| LED segments | A seven-segment display like a bedside alarm clock, with small seconds and a blinking colon |
| Ring | Big digits inside a ring that fills up with the seconds |
| Binary | Each digit as lit dots in binary (hours, minutes, seconds), with the normal time written underneath |

![The four digital layouts in the Dark theme](docs/digital.png)

Digital clocks follow the same themes, colours, 24-hour and **Show seconds** settings as analog ones, and take up a little less height. The flip animation runs at about 60 frames a second only while a card is turning; the rest of the time the widget still redraws just once a second.

**Clock faces.** For analog clocks, right-click → **Clock face** changes every clock. Right-click one clock → **This clock's face** gives just that clock its own design.

![The six clock faces in the Dark theme](docs/faces.png)

| Face | Looks like |
| --- | --- |
| Classic | Tick marks for every minute and hour (the default) |
| Numbers | The hours written 1 to 12 |
| Roman | Roman numerals with a railway-track minute ring |
| Minimal | Just dots and slim hands |
| Stopwatch | An old pocket stopwatch: crown, side pushers, a 5–60 scale and a small 24-hour dial that tells 9am from 9pm |
| Neon | Glowing rings, with the seconds sweeping round the rim as an arc |

**Themes.** Right-click → **Theme**: Daylight (the default), Dark, Light, Cyberpunk or Tactical.

**Daylight** puts each clock on the sky as it is in that city right now, above a dark horizon: pink at dawn, blue at midday, gold late in the afternoon, violet at dusk and starry at night. You can see at a glance who's awake (that's it at the top of this page). **Dark** and **Light** are calmer: silver dials by day and ink-blue ones at night.

![Dark theme](docs/screenshot.png)

![Light theme with 24-hour time](docs/screenshot-light.png)

**Cyberpunk** has neon magenta and cyan with a glow, a cut-corner HUD panel with scanlines, and Bahnschrift digits.

![Cyberpunk theme with the Numbers face](docs/screenshot-cyberpunk.png)

**Tactical** is olive and sand like field kit, with an amber accent, sand-coloured faces by day and night-vision green after dark, on a cut-corner plate with hatching and corner brackets.

![Tactical theme with the Numbers face](docs/screenshot-tactical.png)

**Your own colours.** Right-click → **Colours** opens the Windows colour palette for each part of the widget: background, accent (second hand and master clock), text, day and night clock faces, and day and night hands. Your picks sit on top of whichever theme you choose, and a tick in the menu shows which ones you've changed. **Reset to the theme's colours** puts them back.

## Using it

| To do this | Do this |
| --- | --- |
| Move the widget | Drag it with the left mouse button |
| Change a clock's city | Right-click that clock → **Change time zone** |
| Measure differences from a different clock | Right-click it → **Master clock** |
| Add or remove a clock | Right-click → **Add a clock** / **Remove this clock** |
| Keep it behind windows, normal, or on top | Right-click → **Placement** |
| Stop accidental dragging | Right-click → **Lock position** |
| Change the size | Right-click → **Size** → 25, 50, 75 or 100, or **Custom** to drag a slider or type any number from 1 to 100. The widget resizes as you drag; **Cancel** puts it back |
| Switch between analog and digital | Right-click → **Clock type** |
| Change face or digital layout, theme, colours, 24-hour time, seconds | Right-click → the matching item |
| Reach the menu when the widget is covered | Click the clock icon in the system tray |
| Put the widget back if it's somewhere awkward | Right-click → **Move back to the corner** |
| See which version you have, or get help | Right-click → **About World Clock Widget…** or **Help and updates (GitHub)** |

The **Change time zone** menu has about 100 cities grouped by region, plus "This PC's time zone", which follows your computer's time zone setting (handy when you travel).

In **On the desktop** placement the widget stays behind your other windows. When you press Win+D or click the wallpaper, it comes forward so you can see it.

## Settings file

Everything is saved to `%APPDATA%\WorldClockWidget\config.toml`. Right-click → **Edit settings file…** opens it in Notepad, and changes appear within a second of saving. You can use any [IANA time zone](https://en.wikipedia.org/wiki/List_of_tz_database_time_zones) here, and rename a clock with `label`:

```toml
master = 1            # clock the differences are measured from (1 = leftmost)
use_24_hour = false
second_hand = true
size = 50             # 1 to 100: 50 is normal, 100 is twice as big, 1 is a quarter
theme = "dark"        # dark | light | daylight | cyberpunk | tactical
display = "analog"    # analog | digital
dial = "classic"      # analog face: classic | numbers | roman | minimal | stopwatch | neon
digital = "flip"      # digital layout: flip | segment | ring | binary
layer = "desktop"     # desktop | normal | top
locked = false
opacity = 0.85        # background, 0.3 to 1.0

[colors]              # optional; anything left out comes from the theme
accent = "#2EC4B6"    # also: background, text, day_face, night_face, day_hands, night_hands

[[clock]]
zone = "local"        # this PC's time zone

[[clock]]
label = "Mum & Dad"
zone = "Asia/Kolkata"
dial = "stopwatch"    # optional: this clock's own face

[[clock]]
label = "Team (NYC)"
zone = "America/New_York"
```

If the file has a mistake, the widget tells you what and where, and keeps using the last good settings. Fix it and save, and the widget picks it up. If you change something from the menu before then, your file is first copied to `config.toml.bad` next to it, so your edit isn't lost.

## Removing it

Right-click → untick **Start with Windows** → **Exit**, then delete the exe and the `%APPDATA%\WorldClockWidget` folder.

## How it works

Written in Rust with no GUI framework:

| File | What it does |
| --- | --- |
| `src/win.rs` | The Win32 side, through `windows-sys`: a per-pixel-alpha layered window, tray icon, menus, the Windows colour picker (`ChooseColor`), the Custom size dialog (built from an in-memory dialog template, with a slider that resizes the widget live), start-with-Windows (registry `Run` key), single-instance guard, per-monitor DPI, and z-order handling for desktop placement |
| `src/render.rs` | Draws the widget with [`tiny-skia`](https://github.com/RazrFalcon/tiny-skia) into a pixel buffer, which is handed to Windows with `UpdateLayeredWindow`. Themes are palettes, custom colours override them, and each face design draws its own marks and hands (glow is layered translucent strokes) |
| `src/digital.rs` | The digital layouts. Flip cards are drawn as small images; while one flips, its top half is squashed towards the hinge and then the new bottom half unfolds, each clipped to its half with a mask |
| `src/text.rs` | Turns glyph outlines into anti-aliased paths with [`ab_glyph`](https://github.com/alexheretic/ab-glyph), with letter spacing and glow, using fonts Windows already has (Segoe UI, Bahnschrift, Georgia) so none are bundled |
| `src/clock.rs` | Time-zone maths with [`jiff`](https://github.com/BurntSushi/jiff), which bundles the IANA time-zone database on Windows so daylight-saving rules are correct |
| `src/config.rs` | Settings: TOML load/save, defaults, and keeping values in range |
| `src/cities.rs` | The city list behind the menus |
| `build.rs`, `resources/` | Embeds the exe icon and an application manifest (modern-style controls, per-monitor DPI) |

Because drawing is platform independent, the widget can also be rendered to a PNG on any OS. That's how the screenshots above were made:

```sh
cargo run --release -- --preview out.png --at 2026-10-28T01:47:30Z --local Pacific/Auckland --scale 1.5 --theme cyberpunk --dial numbers
```

The flip-clock GIF is made the same way, frame by frame. Run it on Windows so it draws with the widget's own fonts:

```sh
cargo run --release --example flip_gif -- docs/flip.gif
```

Run the tests with `cargo test`. They cover daylight-saving changes, half- and quarter-hour zones (India, Nepal, Chatham Islands), "yesterday/tomorrow" across the date line, settings parsing (including files from older versions), custom colours, the seven-segment table, that every theme, face design and digital layout renders, and that every city in the menu is a real time zone.

## Licence

MIT
