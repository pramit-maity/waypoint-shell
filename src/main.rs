#![cfg_attr(windows, windows_subsystem = "windows")]
#![deny(unsafe_code)]
#[allow(unsafe_code)]
mod audio;
#[allow(unsafe_code)]
mod profile;
use browser_shell::{
    Result, checks,
    nav::{HOME, address},
    net::Client,
    rustium::render_source,
};
use std::{env, fs::File, io::BufWriter, process::ExitCode, time::Duration};
mod desktop;
mod icons;
mod input;
mod news;
mod online;
mod start;
fn run() -> Result<()> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    match args.first().map(String::as_str) {
        Some("--version" | "-V") => println!("Waypoint 0.8.0 • Rustium 0.7.0"),
        Some("-h" | "--help") => println!(
            "Waypoint Desktop 0.8.0 • Rustium 0.7.0\nwaypoint [ADDRESS]\nwaypoint --self-test\nwaypoint --inspect URL\nwaypoint --snapshot URL OUTPUT.png [WIDTH HEIGHT]\nNo arguments opens a local start page. Only use public test pages."
        ),
        Some("--self-test") => {
            checks::installed()?;
            println!(
                "PASS navigation, history, tabs, HTML, graphics, scrolling, link activation, tab shaping, renderer events and private storage"
            );
        }
        Some("--inspect" | "--snapshot") => {
            let save = args[0] == "--snapshot";
            if !(save && matches!(args.len(), 3 | 5) || !save && args.len() == 2) {
                return Err("See --help for arguments".into());
            }
            let size = if args.len() == 5 {
                [
                    args[3].parse().map_err(|_| "Bad width")?,
                    args[4].parse().map_err(|_| "Bad height")?,
                ]
            } else {
                [1120, 710]
            };
            let client = Client::default();
            let source = client.source(&address(&args[1])?, || false)?;
            let mut page = render_source(source, client, size, 1.)?;
            page.settle(Duration::from_secs(75))?;
            let mut pixels = page.pixels()?;
            if save {
                for p in pixels.as_chunks_mut::<4>().0 {
                    let bg = 255 - p[3];
                    for x in &mut p[..3] {
                        *x = x.saturating_add(bg);
                    }
                    p[3] = 255;
                }
                let file = File::create_new(&args[2]).map_err(|e| e.to_string())?;
                let encoder = image::codecs::png::PngEncoder::new(BufWriter::new(file));
                use image::ImageEncoder;
                encoder
                    .write_image(&pixels, size[0], size[1], image::ExtendedColorType::Rgba8)
                    .map_err(|e| e.to_string())?;
            }
            let links = page.links();
            println!(
                "{}",
                serde_json::json!({
                    "url":page.url.as_str(),
                    "title":page.title,
                    "status":page.status,"media_candidates":page.media.len(),
                    "size":size,
                    "scroll":page.offset(),
                    "extent":page.extent(),
                    "links":links,
                    "requests_finished":page.stats.done(),
                    "resource_failures":page.stats.failed(),
                    "pending":page.stats.pending(),
                    "resources":page.stats.reports(),"nodes":page.nodes,"inline_rules":page.rules,
                    "script_active":page.live.is_some(),"script_errors":page.live.as_ref().map(|l|l.errors),
                    "script_note":page.script_note
                })
            );
        }
        Some("--private") if args.len() == 1 => desktop::launch(address(HOME)?, true)?,
        Some("--url") if args.len() == 2 => {
            let u = url::Url::parse(&args[1]).map_err(|e| e.to_string())?;
            browser_shell::nav::allowed(&u)?;
            if !matches!(u.scheme(), "http" | "https") {
                return Err("Only HTTP and HTTPS links are accepted".into());
            }
            desktop::launch(u, false)?
        }
        Some(s) if s.starts_with('-') || args.len() > 1 => {
            return Err("Unknown arguments. See --help".into());
        }
        _ => desktop::launch(
            address(args.first().map(String::as_str).unwrap_or(HOME))?,
            false,
        )?,
    }
    Ok(())
}
fn main() -> ExitCode {
    let r = std::thread::Builder::new()
        .name("waypoint".into())
        .stack_size(24 * 1024 * 1024)
        .spawn(run);
    match r {
        Ok(t) => match t.join() {
            Ok(Ok(())) => ExitCode::SUCCESS,
            Ok(Err(e)) => {
                eprintln!("waypoint: {e}");
                ExitCode::FAILURE
            }
            Err(_) => ExitCode::FAILURE,
        },
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
