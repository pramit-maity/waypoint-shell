//! New-tab resources never come from a web page or share its cookie jar.
use crate::profile::{Link, Settings};
use browser_shell::{
    Result,
    nav::{self, HOME},
};
use gpui::RenderImage;
use image::{
    Frame, Rgba, RgbaImage,
    imageops::{self, FilterType},
};
use quick_xml::{Reader, events::Event};
use std::{path::PathBuf, sync::Arc, time::Duration};
use url::Url;

pub const PROVIDERS: [&str; 3] = ["DuckDuckGo", "Google", "Bing"];
pub const TOPICS: [&str; 3] = ["World", "Technology", "Science"];
pub const SCENES: [&str; 3] = ["Alpine glow", "Amber dunes", "Polar night"];
pub fn destination(input: &str, provider: usize) -> Result<String> {
    let s = input.trim();
    let u = nav::address(s)?;
    if provider != 0
        && u.host_str() == Some("html.duckduckgo.com")
        && !s.contains("://")
        && !s.starts_with("html.duckduckgo.com")
    {
        let mut target = Url::parse(if provider == 1 {
            "https://www.google.com/search"
        } else {
            "https://www.bing.com/search"
        })
        .unwrap();
        target.query_pairs_mut().append_pair("q", s);
        return Ok(target.into());
    }
    Ok(u.into())
}
pub fn shortcut(title: &str, raw: &str) -> Result<Link> {
    let raw = raw.trim();
    if raw.contains(char::is_whitespace)
        || (!raw.contains("://") && !raw.contains('.') && !raw.starts_with("localhost"))
    {
        return Err("Enter a website address, such as example.org".into());
    }
    let u = nav::address(raw)?;
    if !matches!(u.scheme(), "http" | "https" | "waypoint") || u.as_str() == HOME {
        return Err("Choose a web page to pin".into());
    }
    let name = title.trim();
    Ok(Link {
        title: if name.is_empty() {
            u.host_str().unwrap_or("Website").trim_start_matches("www.")
        } else {
            name
        }
        .chars()
        .take(32)
        .collect(),
        url: u.into(),
    })
}
pub fn clock() -> time::OffsetDateTime {
    time::OffsetDateTime::now_local().unwrap_or_else(|_| time::OffsetDateTime::now_utc())
}
// Static selection is independent of the online daily-photo option.
pub fn scene(s: &Settings, _day: i32) -> usize {
    s.wallpaper.min(SCENES.len() + s.pictures.len() - 1)
}
pub type Picture = Arc<RenderImage>;
pub fn picture(mut img: RgbaImage) -> Picture {
    for p in img.pixels_mut() {
        p.0.swap(0, 2);
    }
    Arc::new(RenderImage::new(vec![Frame::new(img)]))
}
fn landscape(ice: bool) -> RgbaImage {
    let (w, h) = (1440, 900);
    let mut result = RgbaImage::new(w, h);
    let mix = |a: [f32; 3], b: [f32; 3], t: f32| -> [f32; 3] {
        std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t.clamp(0., 1.))
    };
    let (sky, horizon, near, far) = if ice {
        (
            [4., 11., 44.],
            [58., 162., 184.],
            [4., 13., 35.],
            [68., 119., 158.],
        )
    } else {
        (
            [48., 21., 82.],
            [255., 163., 95.],
            [39., 13., 48.],
            [217., 104., 82.],
        )
    };
    let mut seed = 45911041u32;
    for i in 0..w {
        let x = i as f32 / w as f32;
        let mut ridges = [0.; 7];
        for (n, line) in ridges.iter_mut().enumerate() {
            let k = n as f32;
            *line = 0.48
                + 0.065 * k
                + (x * 5.4 + k * 3.19).sin() * 0.078
                + (x * 10. + k * 0.4).cos() * 0.029;
            if ice {
                for s in 0..7 {
                    let m = 2f32.powi(s);
                    *line += (x * 35. * m + k * 2.1 * m).sin() * 0.019 / m;
                }
            }
        }
        for j in 0..h {
            let y = j as f32 / h as f32;
            let mut c = mix(sky, horizon, (y * 1.65).powf(1.4));
            if ice {
                let beam = (x * 8. + y * 1.6).cos() * 0.12 + 0.30 - y;
                let band =
                    (1. - (beam * 4.).abs()).max(0.).powf(2.) * (0.45 + (x * 34.).sin() * 0.05);
                c = mix(c, [45., 252., 183.], band);
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                if seed % 1700 == 0 {
                    c = mix(c, [255.; 3], 0.7)
                }
            } else {
                let d = ((x - 0.77).powi(2) * 2.56 + (y - 0.405).powi(2)).sqrt();
                c = mix(c, [255., 222., 129.], 0.75 * (-d * 5.).exp());
                if d < 0.051 {
                    c = [255., 237., 186.]
                }
            }
            for (n, line) in ridges.iter().enumerate() {
                if y > *line {
                    c = mix(far, near, n as f32 / 6. + (y - line) * 0.9);
                }
            }
            result.put_pixel(i, j, Rgba([c[0] as u8, c[1] as u8, c[2] as u8, 255]))
        }
    }
    result
}
pub fn wallpaper(i: usize, custom: Option<PathBuf>) -> Result<(Picture, Picture)> {
    let image = match i {
        0 => image::load_from_memory(include_bytes!("alpine.png"))
            .map_err(|e| e.to_string())?
            .into_rgba8(),
        1 | 2 => landscape(i == 2),
        _ => {
            let path = custom.ok_or("Choose a local picture first")?;
            if !path.is_file()
                || path.metadata().map_err(|e| e.to_string())?.len() > 25 * 1024 * 1024
            {
                return Err("Choose an image under 25 MB".into());
            }
            let mut reader = image::ImageReader::open(path)
                .map_err(|e| e.to_string())?
                .with_guessed_format()
                .map_err(|e| e.to_string())?;
            if !matches!(
                reader.format(),
                Some(image::ImageFormat::Png | image::ImageFormat::Jpeg | image::ImageFormat::WebP)
            ) {
                return Err("Use a JPEG, PNG or WebP picture".into());
            }
            let mut limits = image::Limits::default();
            limits.max_image_width = Some(8192);
            limits.max_image_height = Some(8192);
            limits.max_alloc = Some(144 << 20);
            reader.limits(limits);
            let d = reader.decode().map_err(|e| e.to_string())?;
            if d.width().max(d.height()) > 2560 {
                d.thumbnail(2560, 2560).into_rgba8()
            } else {
                d.into_rgba8()
            }
        }
    };
    let thumb = imageops::resize(&image, 240, 138, FilterType::Triangle);
    Ok((picture(image), picture(imageops::blur(&thumb, 4.5))))
}
pub fn headlines(topic: usize) -> Result<Vec<Link>> {
    let slug = ["world", "technology", "science_and_environment"][topic.min(2)];
    let url = Url::parse(&format!("https://feeds.bbci.co.uk/news/{slug}/rss.xml")).unwrap();
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| e.to_string())?;
    let loader = browser_loader::Loader::with_limits(browser_loader::Limits {
        max_bytes: 512 * 1024,
        max_redirects: 3,
        timeout: Duration::from_secs(12),
    })
    .map_err(|e| e.to_string())?;
    let r = rt
        .block_on(loader.asset(
            &url,
            url.clone(),
            "application/rss+xml, application/xml, text/xml",
            512 * 1024,
            |p, u| p.origin() == u.origin(),
        ))
        .map_err(|e| e.to_string())?;
    if !r.status.is_success() {
        return Err("Feed unavailable".into());
    }
    parse(&r.body)
}
pub fn parse(body: &[u8]) -> Result<Vec<Link>> {
    if body.len() > 512 * 1024 {
        return Err("Feed too large".into());
    }
    let mut reader = Reader::from_reader(body);
    let (mut inside, mut field) = (false, 0);
    let (mut title, mut addr) = (String::new(), String::new());
    let mut stories = Vec::new();
    loop {
        let text = match reader.read_event().map_err(|e| e.to_string())? {
            Event::Start(e) => {
                match e.name().as_ref() {
                    b"item" => {
                        inside = true;
                        field = 0;
                        title.clear();
                        addr.clear()
                    }
                    b"title" if inside => field = 1,
                    b"link" if inside => field = 2,
                    _ => {}
                }
                continue;
            }
            Event::End(e) => {
                field = 0;
                if e.name().as_ref() == b"item" && inside {
                    inside = false;
                    if let Ok(u) = Url::parse(addr.trim())
                        && u.scheme() == "https"
                        && nav::allowed(&u).is_ok()
                        && matches!(
                            u.host_str(),
                            Some("www.bbc.com" | "www.bbc.co.uk" | "bbc.com" | "bbc.co.uk")
                        )
                        && !title.trim().is_empty()
                        && !stories.iter().any(|v: &Link| v.url == u.as_str())
                    {
                        stories.push(Link {
                            title: title
                                .split_whitespace()
                                .collect::<Vec<_>>()
                                .join(" ")
                                .chars()
                                .take(190)
                                .collect(),
                            url: u.into(),
                        })
                    }
                    if stories.len() == 12 {
                        break;
                    }
                }
                continue;
            }
            Event::Text(t) => t.decode().map_err(|e| e.to_string())?.into_owned(),
            Event::CData(t) => t.decode().map_err(|e| e.to_string())?.into_owned(),
            Event::GeneralRef(r) => quick_xml::escape::unescape(&format!(
                "&{};",
                r.decode().map_err(|e| e.to_string())?
            ))
            .map_err(|e| e.to_string())?
            .into_owned(),
            Event::Eof => break,
            Event::DocType(_) => return Err("Unexpected document type".into()),
            _ => continue,
        };
        match field {
            1 => title.push_str(&text),
            2 => addr.push_str(&text),
            _ => {}
        }
    }
    if stories.is_empty() {
        return Err("No headlines available".into());
    }
    Ok(stories)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn feed_is_text_and_links_are_restricted() {
        let f=parse(br#"<rss><item><title>A &amp; B</title><link>https://www.bbc.com/a</link></item><item><title><![CDATA[Bad]]></title><link>javascript:alert(0)</link></item><item><title>Bad</title><link>https://www.bbc.com.evil.org</link></item></rss>"#).unwrap();
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].title, "A & B");
        assert!(parse(b"<!DOCTYPE xml>").is_err())
    }
    #[test]
    fn address_and_search() {
        assert!(
            destination("rust lang", 1)
                .unwrap()
                .starts_with("https://www.google.com/search?q=")
        );
        assert_eq!(
            destination("example.com", 1).unwrap(),
            "https://example.com/"
        );
        assert!(shortcut("a", "file:///etc/passwd").is_err())
    }
    #[test]
    fn local_wallpaper() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("wall.png");
        RgbaImage::from_pixel(4, 4, Rgba([23, 146, 197, 255]))
            .save(&file)
            .unwrap();
        assert!(wallpaper(3, Some(file.clone())).is_ok());
        std::fs::write(&file, b"This is not an image").unwrap();
        assert!(wallpaper(3, Some(file)).is_err());
        assert!(wallpaper(4, None).is_err());
    }
    #[test]
    fn static_selection_is_stable() {
        let s = Settings {
            wallpaper: 1,
            ..Settings::default()
        };
        assert_eq!(scene(&s, 0), 1);
        assert_eq!(scene(&s, 42), 1)
    }
    #[test]
    #[ignore = "Live network"]
    fn live_topics() {
        for t in 0..3 {
            assert!(headlines(t).unwrap().len() > 2)
        }
    }
}
