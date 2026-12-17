//! Makes the animated flip-clock GIF in the README.
//!
//! ```sh
//! cargo run --release --example flip_gif -- docs/flip.gif
//! ```
//!
//! Run it on Windows to draw with Segoe UI and Bahnschrift like the widget
//! does; elsewhere pass `--fonts REGULAR.ttf BOLD.ttf`. `--theme NAME` picks
//! the theme (default daylight), `--scale N` the size (default 1.5).

use std::fs::File;
use std::path::Path;

use world_clock_widget::clock;
use world_clock_widget::config::Config;
use world_clock_widget::digital::{self, Flip, FLIP_SECONDS};
use world_clock_widget::render;
use world_clock_widget::text::Fonts;

/// The minute changes at this instant: 12:59 → 1:00 in London. The hour card
/// turns too in every clock except India's half-hour zone, and two clocks
/// show day faces and two night ones.
const CHANGE_AT: &str = "2026-10-28T13:00:00Z";
/// Space round the widget, and the colour behind it (a plain dark wallpaper).
const MARGIN: u32 = 20;
const BACKDROP: [u8; 3] = [0x1d, 0x23, 0x2e];
const FLIP_FRAMES: u32 = 14;

fn value<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    let i = args.iter().position(|a| a == flag)?;
    args.get(i + 1).map(String::as_str)
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = args.first().filter(|a| !a.starts_with("--")).ok_or("usage: flip_gif OUT.gif [--theme NAME] [--scale N] [--fonts REGULAR BOLD]")?;
    let theme = value(&args, "--theme").unwrap_or("daylight");
    let scale: f32 = value(&args, "--scale").map_or(Ok(1.5), str::parse).map_err(|e| format!("--scale: {e}"))?;
    let fonts = match args.iter().position(|a| a == "--fonts") {
        Some(i) => match (args.get(i + 1), args.get(i + 2)) {
            (Some(r), Some(b)) => Fonts::from_files(Path::new(r), Path::new(b))?,
            _ => return Err("--fonts needs two files".into()),
        },
        None => Fonts::load_system()?,
    };

    let cfg = Config::from_toml(&format!(
        r#"
        theme = "{theme}"
        display = "digital"
        digital = "flip"
        [[clock]]
        label = "London"
        zone = "Europe/London"
        [[clock]]
        label = "New York"
        zone = "America/New_York"
        [[clock]]
        label = "Mumbai"
        zone = "Asia/Kolkata"
        [[clock]]
        label = "Tokyo"
        zone = "Asia/Tokyo"
        "#
    ))?;
    let clocks = world_clock_widget::resolve_clocks(&cfg);
    let change: jiff::Timestamp = CHANGE_AT.parse().map_err(|e| format!("{e}"))?;
    let at = |seconds: f32| change + jiff::SignedDuration::from_secs_f32(seconds);
    let readings = |t| clock::read_all(t, &clocks, cfg.master_index());

    // What the cards showed just before the change, for the flips.
    let before: Vec<[String; 2]> =
        readings(at(-1.0)).iter().map(|r| digital::card_texts(r, cfg.use_24_hour)).collect();

    // (time, flip progress or none, how long to show the frame in 1/100 s)
    let mut plan = vec![(-2.0, None, 100u16), (-1.0, None, 100)];
    let step = FLIP_SECONDS / FLIP_FRAMES as f32;
    for k in 0..=FLIP_FRAMES {
        plan.push((k as f32 * step, Some(k as f32 / FLIP_FRAMES as f32), (step * 100.0).round() as u16));
    }
    plan.extend([(1.0, None, 100), (2.0, None, 140)]);

    let mut encoder = None;
    for (t, progress, delay) in plan {
        let now = readings(at(t));
        let flips: Vec<Flip> = match progress {
            None => Vec::new(),
            Some(p) => now
                .iter()
                .zip(&before)
                .map(|(r, old)| {
                    let new = digital::card_texts(r, cfg.use_24_hour);
                    let from = [0, 1].map(|i| (old[i] != new[i]).then(|| old[i].clone()));
                    Flip { from, progress: [p, p] }
                })
                .collect(),
        };
        let mut pix = render::render_base(&now, &cfg, scale, &fonts);
        render::draw_hands(&mut pix, &now, &cfg, scale, &fonts, &flips);

        let (w, h) = (pix.width() + 2 * MARGIN, pix.height() + 2 * MARGIN);
        let mut rgba = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h {
            for x in 0..w {
                // (Pixmap::pixel doesn't check x against the width, so check here.)
                let px = x
                    .checked_sub(MARGIN)
                    .zip(y.checked_sub(MARGIN))
                    .filter(|&(px, py)| px < pix.width() && py < pix.height())
                    .and_then(|(px, py)| pix.pixel(px, py));
                // The widget's pixels are premultiplied: lay them over the backdrop.
                let (r, g, b, a) = px.map_or((0, 0, 0, 0), |p| (p.red(), p.green(), p.blue(), p.alpha()));
                let under = |c: u8, bg: u8| c.saturating_add(((bg as u32 * (255 - a as u32)) / 255) as u8);
                rgba.extend([under(r, BACKDROP[0]), under(g, BACKDROP[1]), under(b, BACKDROP[2]), 255]);
            }
        }

        let enc = match &mut encoder {
            Some(enc) => enc,
            None => {
                let file = File::create(out).map_err(|e| format!("{out}: {e}"))?;
                let mut enc = gif::Encoder::new(file, w as u16, h as u16, &[]).map_err(|e| e.to_string())?;
                enc.set_repeat(gif::Repeat::Infinite).map_err(|e| e.to_string())?;
                encoder.insert(enc)
            }
        };
        let mut frame = gif::Frame::from_rgba_speed(w as u16, h as u16, &mut rgba, 10);
        frame.delay = delay;
        enc.write_frame(&frame).map_err(|e| e.to_string())?;
    }
    println!("saved {out}");
    Ok(())
}
