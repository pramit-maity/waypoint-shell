//! Rustium media candidates. Discovery never causes network activity.
//! Fetching requires a user gesture in the host. Only anonymous GETs are used.
use crate::{net::asset_allowed, reader::Site};
use browser_dom::ParseOptions;
use url::Url;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub url: Url,
    pub(crate) same_origin: bool,
}
impl Candidate {
    pub fn direct(url: &Url) -> Self {
        Self {
            url: url.clone(),
            same_origin: false,
        }
    }
}
pub fn extension(u: &Url) -> bool {
    matches!(
        u.path()
            .rsplit_once('.')
            .map(|(_, x)| x.to_ascii_lowercase())
            .as_deref(),
        Some("mp4" | "m4v" | "m4a" | "mp3" | "aac" | "oga" | "ogg" | "flac" | "wav")
    )
}
pub fn playable(mime: &str) -> bool {
    matches!(
        mime.split(';')
            .next()
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase()
            .as_str(),
        "video/mp4"
            | "video/x-m4v"
            | "audio/mp4"
            | "audio/mpeg"
            | "audio/aac"
            | "audio/x-m4a"
            | "audio/wave"
            | "audio/wav"
            | "audio/x-wav"
            | "audio/flac"
            | "audio/ogg"
            | "application/ogg"
    )
}
// Conservatively intersect each policy. Unsupported source expressions fail closed.
fn same_origin_only(policies: &[String]) -> Option<bool> {
    let mut restrict = false;
    for policy in policies.iter().flat_map(|s| s.split(',')) {
        let mut default = None;
        let mut media = None;
        for entry in policy.split(';') {
            let mut tokens = entry.split_ascii_whitespace();
            let Some(name) = tokens.next() else { continue };
            match name.to_ascii_lowercase().as_str() {
                "default-src" if default.is_none() => default = Some(tokens),
                "media-src" if media.is_none() => media = Some(tokens),
                _ => (),
            }
        }
        if let Some(tokens) = media.or(default) {
            let list: Vec<_> = tokens.collect();
            if list.contains(&"*") {
                continue;
            }
            if list.iter().any(|t| t.eq_ignore_ascii_case("'self'")) {
                restrict = true
            } else {
                return None;
            }
        }
    }
    Some(restrict)
}
pub fn discover(page: &Url, html: &str, policies: &[String]) -> Vec<Candidate> {
    let mut result = vec![];
    let Some(only) = same_origin_only(policies) else {
        return result;
    };
    if !matches!(page.scheme(), "http" | "https") {
        return result;
    }
    let Ok(d) = (ParseOptions {
        scripting: true,
        ..Default::default()
    })
    .parse(html) else {
        return result;
    };
    let base = d
        .by_tag("base")
        .find_map(|id| d.node(id).attribute("href"))
        .and_then(|s| page.join(s).ok())
        .filter(|u| asset_allowed(page, u).is_ok())
        .unwrap_or_else(|| page.clone());
    let mut add = |src: &str| {
        if result.len() >= 12 || src.trim().is_empty() || src.len() > 8192 {
            return;
        }
        let Ok(url) = base.join(src.trim()) else {
            return;
        };
        if !matches!(url.scheme(), "http" | "https")
            || asset_allowed(page, &url).is_err()
            || only && page.origin() != url.origin()
            || result.iter().any(|c: &Candidate| c.url == url)
        {
            return;
        }
        result.push(Candidate {
            url,
            same_origin: only,
        })
    };
    for id in d.elements() {
        let n = d.node(id);
        let tag = n.tag_name().unwrap_or_default();
        match tag {
            "video" | "audio" | "source" => {
                if tag == "source"
                    && !d
                        .ancestors(id)
                        .take(2)
                        .any(|a| matches!(d.node(a).tag_name(), Some("audio" | "video")))
                {
                    continue;
                }
                if let Some(src) = n.attribute("src") {
                    if n.attribute("type")
                        .is_some_and(|m| !m.is_empty() && !playable(m))
                    {
                        continue;
                    }
                    if let Ok(u) = base.join(src)
                        && [".m3u8", ".mpd", ".webm", ".ogv", ".mkv"]
                            .iter()
                            .any(|s| u.path().to_ascii_lowercase().ends_with(s))
                    {
                        continue;
                    }
                    add(src);
                }
            }
            "meta"
                if matches!(
                    n.attribute("property"),
                    Some(
                        "og:video"
                            | "og:video:secure_url"
                            | "og:video:url"
                            | "og:audio"
                            | "og:audio:url"
                    )
                ) =>
            {
                if let Some(src) = n.attribute("content")
                    && base.join(src).is_ok_and(|u| extension(&u))
                {
                    add(src)
                }
            }
            "script"
                if Site::at(page) == Some(Site::YouTube)
                    && (page.path() == "/watch" || page.path().starts_with("/shorts/")) =>
            {
                // Only ordinary, directly offered, multiplexed MP4. No protected manifests,
                // separate streams, player-script processing or credential replay.
                let s = d.text_content(id);
                let Some((_, json)) = s.split_once("ytInitialPlayerResponse = ") else {
                    continue;
                };
                let Some(Ok(player)) = serde_json::Deserializer::from_str(json)
                    .into_iter::<serde_json::Value>()
                    .next()
                else {
                    continue;
                };
                if player["playabilityStatus"]["status"] != "OK" {
                    continue;
                }
                if let Some(formats) = player["streamingData"]["formats"].as_array() {
                    for fmt in formats.iter().take(16) {
                        let Some(src) = fmt["url"].as_str() else {
                            continue;
                        };
                        if fmt.get("drmFamilies").is_some() || fmt.get("signatureCipher").is_some()
                        {
                            continue;
                        }
                        if fmt["mimeType"]
                            .as_str()
                            .is_some_and(|s| s.starts_with("video/mp4") && s.contains("avc1"))
                            && Url::parse(src).is_ok_and(|u| {
                                u.scheme() == "https"
                                    && u.host_str()
                                        .is_some_and(|h| h.ends_with(".googlevideo.com"))
                            })
                        {
                            add(src)
                        }
                    }
                }
            }
            _ => (),
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    fn extract(s: &str, p: &[String]) -> Vec<Candidate> {
        discover(&Url::parse("https://media.test/news").unwrap(), s, p)
    }
    #[test]
    fn markup() {
        let sources = extract(
            r#"<base href="/dir/"><picture><source src="other.mp4"></picture><video><source type="video/webm" src="a.webm"><source type="video/mp4" src="v.mp4"></video><audio src="/s.mp3"></audio><meta property="og:video" content="/dir/v.mp4">"#,
            &[],
        );
        assert_eq!(sources.len(), 2);
        assert_eq!(sources[0].url.as_str(), "https://media.test/dir/v.mp4");
    }
    #[test]
    fn destinations() {
        let sources = extract(
            r#"<video src="javascript:alert(1)"></video><video src="http://site.test/v.mp4"></video><video src="https://127.0.0.1/"></video><video src="data:,bad"></video><audio src="https://a:b@site.test/file.mp3"></audio>"#,
            &[],
        );
        assert!(sources.is_empty())
    }
    #[test]
    fn respects_media_policy() {
        let h = "<video src='/1.mp4'></video><video src='https://other.test/2.mp4'></video>";
        assert_eq!(
            extract(h, &["default-src 'none'; media-src 'self';".into()]).len(),
            1
        );
        assert!(extract(h, &["default-src *".into(), "media-src 'none'".into()]).is_empty());
        assert!(extract(h, &["media-src 'self', default-src 'none'".into()]).is_empty());
    }
}
