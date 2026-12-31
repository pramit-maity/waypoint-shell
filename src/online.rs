//! Public browser artwork. Separate loaders use no page cookies or browsing history.
use crate::start::{self, Picture};
use browser_shell::Result;
use image::{ImageReader, imageops};
use std::{
    fs,
    io::{Cursor, Write},
    path::Path,
    time::Duration,
};
use url::Url;
const PHOTO_LIMIT: usize = 8 << 20;
const FEED: &str = "https://www.bing.com/HPImageArchive.aspx?format=js&idx=0&n=2&mkt=en-US";
fn fetch(url: &Url, limit: usize, accept: &str) -> Result<Vec<u8>> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| e.to_string())?;
    let client = browser_loader::Loader::with_limits(browser_loader::Limits {
        max_bytes: limit,
        max_redirects: 3,
        timeout: Duration::from_secs(14),
    })
    .map_err(|e| e.to_string())?;
    let reply = runtime
        .block_on(client.asset(url, url.clone(), accept, limit, |page, u| {
            page.origin() == u.origin()
        }))
        .map_err(|e| e.to_string())?;
    if !reply.status.is_success() {
        return Err(format!("Download failed ({})", reply.status));
    }
    Ok(reply.body.to_vec())
}
fn decode(bytes: &[u8], max: u32) -> Result<image::DynamicImage> {
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| e.to_string())?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(max);
    limits.max_image_height = Some(max);
    limits.max_alloc = Some((max as u64).pow(2) * 8);
    reader.limits(limits);
    reader.decode().map_err(|e| e.to_string())
}
pub fn icon_url(raw: &str) -> Option<Url> {
    let mut url = Url::parse(raw).ok()?;
    if !matches!(url.scheme(), "http" | "https") || url.username() != "" || url.password().is_some()
    {
        return None;
    }
    url.set_path("/favicon.ico");
    url.set_query(None);
    url.set_fragment(None);
    Some(url)
}
pub fn favicon(url: &Url) -> Result<Picture> {
    let bytes = fetch(url, 512 << 10, "image/*")?;
    let pic = decode(&bytes, 1024)?;
    Ok(start::picture(pic.thumbnail(48, 48).into_rgba8()))
}
fn entry(data: &[u8]) -> Result<(Url, String)> {
    let feed: serde_json::Value = serde_json::from_slice(data).map_err(|e| e.to_string())?;
    let first = &feed["images"][0];
    let path = first["url"]
        .as_str()
        .filter(|v| v.starts_with("/th?id=OHR.") && v.len() <= 768)
        .ok_or("Unknown photo path")?;
    let url = Url::parse("https://www.bing.com")
        .unwrap()
        .join(path)
        .map_err(|e| e.to_string())?;
    if url.host_str() != Some("www.bing.com") || url.scheme() != "https" {
        return Err("Invalid daily image host".into());
    }
    let credit = first["copyright"]
        .as_str()
        .unwrap_or("Daily photograph")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    Ok((
        url,
        format!("Bing · {}", credit.chars().take(200).collect::<String>()),
    ))
}
type Wall = (Picture, Picture);
fn photo(bytes: &[u8]) -> Result<Wall> {
    if !bytes.starts_with(&[0xff, 0xd8, 0xff]) || bytes.len() > PHOTO_LIMIT {
        return Err("Invalid photo".into());
    }
    let picture = decode(bytes, 4096)?;
    if picture.width() < 640 || picture.height() < 360 {
        return Err("Image is too small".into());
    }
    let thumb = picture.thumbnail(240, 138).into_rgba8();
    Ok((
        start::picture(picture.into_rgba8()),
        start::picture(imageops::blur(&thumb, 4.5)),
    ))
}
// One atomic record so interrupted downloads never replace a working photograph.
fn save(dir: &Path, when: i64, credit: &str, body: &[u8]) -> std::io::Result<()> {
    fs::create_dir_all(dir)?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    writeln!(tmp, "{when} {credit}")?;
    tmp.write_all(body)?;
    tmp.persist(dir.join("daily-photo-v1"))?;
    Ok(())
}
fn cached(dir: &Path) -> Option<(i64, String, Wall)> {
    let path = dir.join("daily-photo-v1");
    if fs::metadata(&path).ok()?.len() > PHOTO_LIMIT as u64 + 1024 {
        return None;
    }
    let bytes = fs::read(path).ok()?;
    let e = bytes.iter().take(1024).position(|x| *x == b'\n')?;
    let (when, credit) = std::str::from_utf8(&bytes[..e]).ok()?.split_once(' ')?;
    Some((
        when.parse().ok()?,
        credit.to_owned(),
        photo(&bytes[e + 1..]).ok()?,
    ))
}
fn live() -> Result<(String, Vec<u8>, Wall)> {
    let (url, credit) = entry(&fetch(
        &Url::parse(FEED).unwrap(),
        65536,
        "application/json",
    )?)?;
    let bytes = fetch(&url, PHOTO_LIMIT, "image/jpeg")?;
    let wall = photo(&bytes)?;
    Ok((credit, bytes, wall))
}
pub fn daily(private: bool, force: bool) -> Result<(Wall, String)> {
    let dir = if private {
        None
    } else {
        crate::profile::root().ok()
    };
    let old = dir.as_deref().and_then(cached);
    let now = start::clock();
    // Recheck during the day, since Bing's publishing time varies by market.
    if !force
        && let Some((when, _, _)) = &old
        && (0..10800).contains(&(now.unix_timestamp() - when))
        && time::OffsetDateTime::from_unix_timestamp(*when)
            .is_ok_and(|t| t.to_offset(now.offset()).date() == now.date())
    {
        let (_, credit, wall) = old.unwrap();
        return Ok((wall, credit));
    }
    match live() {
        Ok((credit, bytes, wall)) => {
            if let Some(dir) = dir {
                let _ = save(&dir, now.unix_timestamp(), &credit, &bytes);
            }
            Ok((wall, credit))
        }
        Err(_) => match old {
            Some((_, credit, wall)) => Ok((wall, format!("Saved photo · {credit}"))),
            None => Ok((
                start::wallpaper(0, None)?,
                "Daily photo offline · Alpine glow".into(),
            )),
        },
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_redirect_in_metadata() {
        assert!(entry(br#"{"images":[{"url":"//other.test/file.jpg"}]}"#).is_err());
        assert!(entry(br#"{"images":[{"url":"/th?id=OHR.Test.jpg"}]}"#).is_ok());
        assert!(photo(b"<html>bad gateway</html>").is_err());
    }
    #[test]
    fn exact_origin_only() {
        assert_eq!(
            icon_url("https://a.test/p?secret=x#frag").unwrap().as_str(),
            "https://a.test/favicon.ico"
        );
        assert!(icon_url("file:///bad").is_none());
    }
    #[test]
    fn offline_cache_roundtrip() {
        let path = tempfile::tempdir().unwrap();
        let mut jpeg = Cursor::new(Vec::new());
        image::DynamicImage::new_rgb8(640, 360)
            .write_to(&mut jpeg, image::ImageFormat::Jpeg)
            .unwrap();
        save(path.path(), 123, "Bing · example", &jpeg.into_inner()).unwrap();
        let (ts, label, _) = cached(path.path()).unwrap();
        assert_eq!((ts, label.as_str()), (123, "Bing · example"));
        fs::write(path.path().join("daily-photo-v1"), b"truncated").unwrap();
        assert!(cached(path.path()).is_none());
    }
    #[test]
    #[ignore = "live daily image"]
    fn live_photo() {
        let (label, data, _) = live().unwrap();
        println!("{label}, {} bytes", data.len());
    }
    #[test]
    #[ignore = "live website favicons"]
    fn live_icons() {
        for host in ["www.youtube.com", "www.facebook.com", "www.instagram.com"] {
            favicon(&icon_url(&format!("https://{host}/")).unwrap()).unwrap();
            println!("{host}");
        }
    }
}
