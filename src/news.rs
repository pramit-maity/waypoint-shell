//! Independent, anonymous RSS fetches. The source and topic belong to the
//! configured endpoint, not to claims made inside an untrusted feed.
use browser_shell::{Result, nav};
use quick_xml::{Reader, events::Event};
use std::{collections::HashSet, time::Duration};
use time::{
    OffsetDateTime,
    format_description::well_known::{Rfc2822, Rfc3339},
};
use url::Url;
const LIMIT: usize = 1024 * 1024;
#[derive(Debug, Clone)]
pub struct Story {
    pub title: String,
    pub url: String,
    pub publisher: &'static str,
    published: i64,
}
#[derive(Clone, Copy)]
struct Feed(&'static str, &'static str, &'static str);
const H: &str = "www.thehindu.com";
const E: &str = "indianexpress.com";
const FEEDS: [[Feed; 3]; 4] = [
    [
        Feed(
            "THE HINDU",
            H,
            "https://www.thehindu.com/news/international/feeder/default.rss",
        ),
        Feed(
            "INDIAN EXPRESS",
            E,
            "https://indianexpress.com/section/world/feed/",
        ),
        Feed(
            "BBC",
            "www.bbc.co.uk",
            "https://feeds.bbci.co.uk/news/world/rss.xml",
        ),
    ],
    [
        Feed(
            "THE HINDU",
            H,
            "https://www.thehindu.com/sci-tech/technology/feeder/default.rss",
        ),
        Feed(
            "INDIAN EXPRESS",
            E,
            "https://indianexpress.com/section/technology/feed/",
        ),
        Feed(
            "BBC",
            "www.bbc.co.uk",
            "https://feeds.bbci.co.uk/news/technology/rss.xml",
        ),
    ],
    [
        Feed(
            "THE HINDU",
            H,
            "https://www.thehindu.com/sci-tech/science/feeder/default.rss",
        ),
        Feed(
            "TIMES OF INDIA",
            "timesofindia.indiatimes.com",
            "https://timesofindia.indiatimes.com/rssfeeds/-2128672765.cms",
        ),
        Feed(
            "INDIAN EXPRESS",
            E,
            "https://indianexpress.com/section/technology/science/feed/",
        ),
    ],
    [
        Feed(
            "THE HINDU",
            H,
            "https://www.thehindu.com/news/national/feeder/default.rss",
        ),
        Feed(
            "INDIAN EXPRESS",
            E,
            "https://indianexpress.com/section/india/feed/",
        ),
        Feed(
            "NDTV",
            "www.ndtv.com",
            "https://feeds.feedburner.com/ndtvnews-india-news",
        ),
    ],
];
fn relevant(topic: usize, title: &str, u: &Url) -> bool {
    let path = u.path();
    if topic == 1 && path.contains("/science/") {
        return false;
    }
    if topic != 2 {
        return true;
    }
    if ![
        "/science/",
        "/sci-tech/science/",
        "/article/technology/science/",
    ]
    .iter()
    .any(|s| path.starts_with(s))
    {
        return false;
    }
    let h = title.to_lowercase();
    if [
        "weather warning",
        "weather forecast",
        "parade postponed",
        "avalanche kills",
        "death toll",
        "tornado hits",
        "snow warning",
        "strong winds",
        "astrology",
        "horoscope",
    ]
    .iter()
    .any(|s| h.contains(s))
    {
        return false;
    }
    [
        "scien",
        "discover",
        "research",
        "experiment",
        "archaeo",
        "astrono",
        "galax",
        "cosmo",
        "asteroid",
        "telescope",
        "physics",
        "physicist",
        "particle",
        "quantum",
        "fossil",
        "evolution",
        "genet",
        "genom",
        "dinosaur",
        "microb",
        "bacteri",
        "neuro",
        "biolog",
        "volcan",
        "geolog",
        "methane",
        "climat",
        "glacier",
        "species",
        "molecul",
        "extinct",
        "satellite",
        "planet",
        "lunar",
        "solar",
        "orbit",
        "jupiter",
        "supernova",
        "mathemat",
        "spacecraft",
        "disease",
        "cancer",
        "vaccine",
        "ecosystem",
        "biodivers",
        "eclipse",
        "meteor",
        "geophys",
        "robot",
        "seismic",
        "homin",
        "prehistor",
        "black hole",
        "milky way",
        "ocean",
        "deep sea",
        "light-year",
    ]
    .iter()
    .any(|s| h.contains(s))
        || h.split(|c: char| !c.is_alphanumeric()).any(|w| {
            matches!(
                w,
                "nasa"
                    | "isro"
                    | "esa"
                    | "mars"
                    | "moon"
                    | "space"
                    | "sun"
                    | "dna"
                    | "rna"
                    | "study"
                    | "studies"
                    | "cells"
                    | "brain"
                    | "ice"
                    | "atoms"
                    | "fusion"
            )
        })
}
fn item(feed: Feed, topic: usize, data: &[String; 3], now: i64) -> Option<Story> {
    let title = data[0].split_whitespace().collect::<Vec<_>>().join(" ");
    let date = data[2].trim();
    let published = OffsetDateTime::parse(date, &Rfc2822)
        .or_else(|_| OffsetDateTime::parse(date, &Rfc3339))
        .ok()?
        .unix_timestamp();
    let mut u = Url::parse(data[1].trim()).ok()?;
    if u.scheme() != "https"
        || u.port().is_some()
        || nav::allowed(&u).is_err()
        || !(u.host_str() == Some(feed.1)
            || (feed.0 == "BBC" && u.host_str() == Some("www.bbc.com")))
        || title.is_empty()
        || !relevant(topic, &title, &u)
        || !(now - 14 * 86400..=now + 3600).contains(&published)
    {
        return None;
    }
    u.set_fragment(None);
    Some(Story {
        title: title.chars().take(190).collect(),
        url: u.into(),
        publisher: feed.0,
        published,
    })
}
fn parse(feed: Feed, topic: usize, body: &[u8], now: i64) -> Result<Vec<Story>> {
    if body.len() > LIMIT {
        return Err("Feed too large".into());
    }
    let mut reader = Reader::from_reader(body);
    let mut data = [String::new(), String::new(), String::new()];
    let (mut depth, mut inside, mut field) = (0usize, None, None);
    let mut list = vec![];
    loop {
        let txt = match reader.read_event().map_err(|e| e.to_string())? {
            Event::Start(e) => {
                depth += 1;
                if depth > 48 {
                    return Err("Feed nesting limit".into());
                }
                if e.name().as_ref() == b"item" && inside.is_none() {
                    inside = Some(depth);
                    data.iter_mut().for_each(String::clear);
                } else if inside == Some(depth - 1) {
                    field = match e.name().as_ref() {
                        b"title" => Some(0),
                        b"link" => Some(1),
                        b"pubDate" | b"dc:date" => Some(2),
                        _ => None,
                    };
                }
                continue;
            }
            Event::End(e) => {
                if inside == Some(depth) && e.name().as_ref() == b"item" {
                    inside = None;
                    if let Some(story) = item(feed, topic, &data, now) {
                        list.push(story)
                    }
                }
                depth = depth.checked_sub(1).ok_or("Malformed feed")?;
                if inside == Some(depth) {
                    field = None
                }
                continue;
            }
            Event::DocType(_) => return Err("Unexpected document type".into()),
            Event::Eof => break,
            _ if field.is_none() => continue,
            Event::CData(t) => t.decode().map_err(|e| e.to_string())?.into_owned(),
            Event::Text(t) => t.decode().map_err(|e| e.to_string())?.into_owned(),
            Event::GeneralRef(r) => quick_xml::escape::unescape(&format!(
                "&{};",
                r.decode().map_err(|e| e.to_string())?
            ))
            .map_err(|e| e.to_string())?
            .into_owned(),
            _ => continue,
        };
        if let Some(i) = field {
            if data[i].len() + txt.len() > 8192 {
                return Err("Oversized feed field".into());
            }
            data[i].push_str(&txt)
        }
    }
    if depth != 0 {
        return Err("Truncated feed".into());
    }
    list.sort_by_key(|s| std::cmp::Reverse(s.published));
    list.truncate(32);
    Ok(list)
}
fn combine(mut feeds: Vec<Vec<Story>>) -> Vec<Story> {
    feeds.sort_by_key(|v| std::cmp::Reverse(v.first().map(|s| s.published)));
    let (mut urls, mut titles) = (HashSet::new(), HashSet::new());
    let mut out = vec![];
    for i in 0..32 {
        for list in &feeds {
            if let Some(s) = list.get(i) {
                let key = s
                    .title
                    .to_lowercase()
                    .chars()
                    .filter(|c| c.is_alphanumeric())
                    .collect::<String>();
                if !key.is_empty() && !titles.contains(&key) && urls.insert(s.url.clone()) {
                    titles.insert(key);
                    out.push(s.clone());
                }
                if out.len() == 36 {
                    return out;
                }
            }
        }
    }
    out
}
pub fn headlines(topic: usize) -> Result<Vec<Story>> {
    let sources = *FEEDS.get(topic).ok_or("Unknown topic")?;
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| e.to_string())?;
    let loader = browser_loader::Loader::with_limits(browser_loader::Limits {
        max_bytes: LIMIT,
        max_redirects: 3,
        timeout: Duration::from_secs(10),
    })
    .map_err(|e| e.to_string())?
    .with_revalidation(true);
    let now = OffsetDateTime::now_utc().unix_timestamp();
    let v = rt.block_on(async {
        let mut tasks = tokio::task::JoinSet::new();
        for (i, feed) in sources.into_iter().enumerate() {
            let loader = loader.clone();
            tasks.spawn(async move {
                let url = Url::parse(feed.2).ok()?;
                let r = loader
                    .asset(
                        &url,
                        url.clone(),
                        "application/rss+xml, application/xml, text/xml",
                        LIMIT,
                        |p, u| p.origin() == u.origin(),
                    )
                    .await
                    .ok()?;
                if !r.status.is_success() {
                    return None;
                }
                Some((i, parse(feed, topic, &r.body, now).ok()?))
            });
        }
        let mut sets = vec![vec![]; sources.len()];
        while let Some(done) = tasks.join_next().await {
            if let Ok(Some((i, v))) = done {
                sets[i] = v
            }
        }
        combine(sets)
    });
    if v.is_empty() {
        Err("No current headlines".into())
    } else {
        Ok(v)
    }
}
pub fn refresh(old: &[Story], new: &[Story], offset: usize, manual: bool) -> (usize, bool) {
    if new.is_empty() {
        return (0, false);
    }
    if let Some(i) = new
        .iter()
        .position(|n| !old.iter().any(|o| o.url == n.url && o.title == n.title))
    {
        return (i, true);
    }
    let pos = old
        .get(offset)
        .and_then(|s| new.iter().position(|n| n.url == s.url))
        .unwrap_or_default();
    (
        if manual && new.len() > 3 {
            (pos + 3) % new.len()
        } else {
            pos
        },
        false,
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    fn fixture(topic: usize, source: usize, title: &str, path: &str) -> Vec<Story> {
        let feed = FEEDS[topic][source];
        parse(feed,topic,format!("<rss><item><title>{title}</title><link>https://{}{path}</link><pubDate>Fri, 02 Jan 1970 00:00:00 GMT</pubDate></item></rss>",feed.1).as_bytes(),86400).unwrap()
    }
    #[test]
    fn sections_and_science() {
        for title in [
            "Storm Eric to bring snow and strong winds",
            "Tornado hits LA as powerful storm upends California",
            "California’s Rose Parade postponed for first time",
            "At least 31 dead after avalanche buries Kashmir village",
        ] {
            assert!(fixture(2, 0, title, "/sci-tech/science/a").is_empty())
        }
        assert!(fixture(2, 1, "New research on Jupiter", "/weather/").is_empty());
        assert_eq!(
            fixture(
                2,
                0,
                "<![CDATA[ISRO studies the Moon]]>",
                "/sci-tech/science/a"
            )
            .len(),
            1
        );
        assert!(fixture(1, 1, "A new discovery", "/article/technology/science/a").is_empty());
    }
    #[test]
    fn strict_feed_links_and_text() {
        for raw in ["<!DOCTYPE xml>", "<rss><item>"] {
            assert!(parse(FEEDS[0][0], 0, raw.as_bytes(), 0).is_err())
        }
        assert!(fixture(0, 0, "A", ".evil.org/post").is_empty());
        assert!(fixture(0, 0, "A", "@evil.org/post").is_empty());
        assert_eq!(fixture(0, 1, "A &amp; B", "/a")[0].title, "A & B");
    }
    #[test]
    fn freshness_and_mixing() {
        let a = fixture(3, 0, "One", "/a");
        let b = fixture(3, 1, "Two", "/b");
        let mut list = combine(vec![a.clone(), b, a]);
        assert_eq!(list.len(), 2);
        assert_ne!(list[0].publisher, list[1].publisher);
        for k in ["c", "d", "e"] {
            list.extend(fixture(3, 2, k, &format!("/{k}")))
        }
        assert_eq!(refresh(&list, &list, 0, true), (3, false));
        assert_eq!(refresh(&list, &list, 3, false), (3, false));
        assert_eq!(refresh(&list[..3], &list, 0, true), (3, true));
        assert!(parse(FEEDS[0][0],0,b"<rss><item><title>Old</title><link>https://www.thehindu.com/old</link><pubDate>Fri, 02 Jan 1970 00:00:00 GMT</pubDate></item></rss>",2000000).unwrap().is_empty());
    }
}
