//! Render publicly supplied document data as inert HTML. No additional
//! requests, login forms, remote assets or script evaluation in this view.
use browser_dom::{Document, ParseOptions};
use serde_json::Value;
use std::{collections::HashSet, fmt::Write};
use url::Url;
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Site {
    Google,
    Reddit,
    YouTube,
    Facebook,
    Instagram,
}
impl Site {
    pub fn at(url: &Url) -> Option<Self> {
        if url.scheme() != "https" || url.port().is_some() || crate::nav::allowed(url).is_err() {
            return None;
        }
        match url.host_str()? {
            "www.google.com" | "google.com" | "www.google.co.in" | "google.co.in"
                if matches!(
                    url.path(),
                    "/" | "/search" | "/webhp" | "/httpservice/retry/enablejs"
                ) =>
            {
                Some(Self::Google)
            }
            "www.reddit.com" | "reddit.com" | "old.reddit.com" => Some(Self::Reddit),
            "www.youtube.com" | "m.youtube.com" | "youtube.com" => Some(Self::YouTube),
            "www.facebook.com" | "m.facebook.com" | "facebook.com" => Some(Self::Facebook),
            "www.instagram.com" | "instagram.com" => Some(Self::Instagram),
            _ => None,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Google => "Google",
            Self::Reddit => "Reddit",
            Self::YouTube => "YouTube",
            Self::Facebook => "Facebook",
            Self::Instagram => "Instagram",
        }
    }
    fn key(self) -> &'static str {
        if self == Self::YouTube {
            "search_query"
        } else {
            "q"
        }
    }
    pub fn endpoint(self) -> Option<&'static str> {
        match self {
            Self::Google => Some("https://www.google.com/search"),
            Self::YouTube => Some("https://www.youtube.com/results"),
            Self::Reddit => Some("https://www.reddit.com/search/"),
            _ => None,
        }
    }
    pub fn search(self, terms: &str) -> Option<Url> {
        let terms = terms.trim();
        if terms.is_empty() || terms.len() > 2048 || terms.chars().any(char::is_control) {
            return None;
        }
        let mut u = Url::parse(self.endpoint()?).ok()?;
        u.query_pairs_mut().append_pair(self.key(), terms);
        crate::nav::allowed(&u).ok()?;
        Some(u)
    }
}
fn clean(text: &str, n: usize) -> String {
    text.chars()
        .filter(|c| {
            !matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')
                && (!c.is_control() || c.is_whitespace())
        })
        .take(n)
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
fn meta(d: &Document, name: &str) -> String {
    d.by_tag("meta")
        .find_map(|id| {
            let n = d.node(id);
            let p = n.attribute("property").or_else(|| n.attribute("name"))?;
            p.eq_ignore_ascii_case(name)
                .then(|| clean(n.attribute("content").unwrap_or(""), 650))
        })
        .unwrap_or_default()
}
#[derive(Default)]
struct Cards {
    markup: String,
    seen: HashSet<Url>,
}
impl Cards {
    fn link(&mut self, u: Url, title: &str, byline: &str) {
        let title = clean(title, 210);
        if title.is_empty()
            || self.seen.len() >= 48
            || !matches!(u.scheme(), "http" | "https")
            || crate::nav::allowed(&u).is_err()
            || !self.seen.insert(u.clone())
        {
            return;
        }
        let host = u.host_str().unwrap_or_default();
        let by = if byline.is_empty() {
            host.to_owned()
        } else {
            format!("{}   ·   {host}", clean(byline, 135))
        };
        let _ = write!(
            self.markup,
            r#"<section><p>{}</p><a href="{}">{}</a></section>"#,
            escape(&by),
            escape(u.as_str()),
            escape(&title)
        );
    }
    fn google(&mut self, d: &Document, url: &Url) {
        for id in d.by_tag("h3").take(80) {
            let Some(href) = d.ancestors(id).chain(d.subtree(id).take(16)).find_map(|i| {
                let n = d.node(i);
                if n.tag_name() == Some("a") {
                    n.attribute("href")
                } else {
                    None
                }
            }) else {
                continue;
            };
            let Ok(mut target) = url.join(href) else {
                continue;
            };
            if target.origin() == url.origin() && target.path() == "/url" {
                let Some(dest) = target
                    .query_pairs()
                    .find(|(k, _)| k == "q" || k == "url")
                    .and_then(|(_, v)| Url::parse(&v).ok())
                else {
                    continue;
                };
                target = dest;
            }
            self.link(target, &d.text_content(id), "");
        }
    }
    fn posts(&mut self, d: &Document, url: &Url) {
        for id in d
            .by_tag("shreddit-post")
            .chain(d.by_tag("article"))
            .take(70)
        {
            let node = d.node(id);
            let h = node.attribute("post-title").map(str::to_owned).or_else(|| {
                d.subtree(id)
                    .take(150)
                    .find(|&i| matches!(d.node(i).tag_name(), Some("h1" | "h2" | "h3")))
                    .map(|i| d.text_content(i))
            });
            let href = node.attribute("permalink").or_else(|| {
                d.subtree(id).take(160).find_map(|i| {
                    d.node(i)
                        .attribute("href")
                        .filter(|s| s.contains("/comments/"))
                })
            });
            if let (Some(title), Some(target)) = (h, href.and_then(|h| url.join(h).ok()))
                && Site::at(&target) == Some(Site::Reddit)
            {
                self.link(
                    target,
                    &title,
                    node.attribute("subreddit-prefixed-name").unwrap_or(""),
                )
            }
        }
    }
    fn videos(&mut self, d: &Document) {
        fn text(v: &Value) -> String {
            if let Some(s) = v["simpleText"].as_str() {
                return clean(s, 300);
            }
            v["runs"]
                .as_array()
                .into_iter()
                .flatten()
                .take(12)
                .filter_map(|v| v["text"].as_str())
                .map(|s| s.chars().take(300).collect::<String>())
                .collect()
        }
        for id in d.by_tag("script").take(512) {
            let data = d.text_content(id);
            let Some((_, tail)) = data.split_once("ytInitialData") else {
                continue;
            };
            let Some(json) = tail.trim_start().strip_prefix('=') else {
                continue;
            };
            if json.len() > 4 * 1024 * 1024 {
                continue;
            }
            let Some(Ok(root)) = serde_json::Deserializer::from_str(json)
                .into_iter::<Value>()
                .next()
            else {
                continue;
            };
            let mut stack = vec![&root];
            let mut budget = 100000;
            while let Some(node) = stack.pop() {
                if budget == 0 || self.seen.len() >= 48 {
                    break;
                }
                budget -= 1;
                if let Some(v) = node
                    .get("videoRenderer")
                    .or_else(|| node.get("compactVideoRenderer"))
                    && let Some(code) = v["videoId"].as_str()
                    && code.len() == 11
                    && code
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
                {
                    let owner = text(v.get("ownerText").unwrap_or(&v["shortBylineText"]));
                    let detail = [owner, text(&v["lengthText"]), text(&v["publishedTimeText"])]
                        .into_iter()
                        .filter(|s| !s.is_empty())
                        .collect::<Vec<_>>()
                        .join("   ·   ");
                    self.link(
                        Url::parse(&format!("https://www.youtube.com/watch?v={code}")).unwrap(),
                        &text(&v["title"]),
                        &detail,
                    );
                    continue;
                }
                match node {
                    Value::Array(a) => stack.extend(a.iter().take(500).rev()),
                    Value::Object(o) => stack.extend(o.values().take(500).rev()),
                    _ => {}
                }
                if stack.len() > 20000 {
                    break;
                }
            }
            if !self.seen.is_empty() {
                break;
            }
        }
    }
}
pub struct View {
    pub markup: String,
    pub note: &'static str,
}
pub fn view(url: &Url, html: &str) -> Option<View> {
    let site = Site::at(url)?;
    let doc = ParseOptions {
        scripting: true,
        ..Default::default()
    }
    .parse(html)
    .ok()?;
    let title = meta(&doc, "og:title");
    let mut description = meta(&doc, "og:description");
    if description.is_empty() {
        description = meta(&doc, "description")
    }
    let mut cards = Cards::default();
    let query = url
        .query_pairs()
        .find(|(k, _)| k == site.key())
        .map(|(_, q)| clean(&q, 110))
        .unwrap_or_default();
    let mut heading = if query.is_empty() {
        site.name().to_owned()
    } else {
        format!("{}   /   {}", site.name(), query)
    };
    let mut diagnostic = false;
    let message = match site {
        Site::Google => {
            cards.google(&doc, url);
            if !cards.seen.is_empty() {
                "Search results included in the document. Interactive panels are unavailable."
            } else if url.path() == "/httpservice/retry/enablejs"
                || html.contains("/httpservice/retry/enablejs")
            {
                diagnostic = true;
                if !query.is_empty()
                    && let Some((_, term)) = url.query_pairs().find(|(k, _)| k == "q")
                {
                    let mut alt = Url::parse("https://html.duckduckgo.com/html/").ok()?;
                    alt.query_pairs_mut().append_pair("q", &term);
                    cards.link(
                        alt,
                        "Search for these terms on DuckDuckGo",
                        "Optional · sends your query to another provider",
                    );
                }
                "Google requested a JavaScript check that Rustium could not finish. No search results were returned. Reload to try Google again."
            } else {
                return None;
            }
        }
        Site::Reddit => {
            cards.posts(&doc, url);
            if !cards.seen.is_empty() {
                "Public posts supplied by Reddit. Voting, posting and account controls are unavailable."
            } else if html.contains("js_challenge") {
                diagnostic = true;
                "Reddit requested a JavaScript check that Rustium could not finish. No posts were returned. Reload to retry."
            } else {
                return None;
            }
        }
        Site::YouTube => {
            cards.videos(&doc);
            if !title.is_empty() && query.is_empty() {
                heading = title
            }
            if url.path() == "/watch" || url.path().starts_with("/shorts/") {
                "This view supports public video details and links. Use Play when the page supplies a supported MP4."
            } else if !cards.seen.is_empty() {
                "Video listings from the page. Open a title for its details. Playback depends on a directly supplied MP4."
            } else if matches!(url.path(), "/" | "/results") {
                diagnostic = true;
                "YouTube supplied no video listings. Search from the toolbar or type yt followed by a topic in the address bar."
            } else {
                return None;
            }
        }
        Site::Facebook | Site::Instagram => {
            if doc.by_tag("article").next().is_some()
                || doc.by_tag("form").next().is_some()
                || doc
                    .by_tag("p")
                    .take(100)
                    .any(|id| doc.text_content(id).trim().len() > 48)
            {
                return None;
            }
            if !title.is_empty() {
                heading = title;
            }
            if description.is_empty() || url.path() == "/" {
                diagnostic = true;
                "The site supplied no public posts in this document. Interactive feeds and sign-in are unavailable."
            } else {
                "Public page description only. Interactive feeds and sign-in are unavailable."
            }
        }
    };
    let note = if diagnostic {
        "Rustium · site content unavailable"
    } else {
        "Rustium · reading view"
    };
    let text =
        if !diagnostic && !description.is_empty() && !matches!(site, Site::Google | Site::Reddit) {
            format!("<p class=summary>{}</p>", escape(&description))
        } else {
            String::new()
        };
    let h = escape(&heading);
    let markup = format!(
        r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><title>{h}</title><style>
html,body{{background:#f3f6f8;color:#132c3b;margin:0;font:17px/1.50 sans-serif}}
main{{max-width:870px;margin:0 auto;padding:44px 28px}}
header{{border-top:4px solid #137669;padding-top:18px}}
small{{color:#12655b;font-size:14px;font-weight:700;letter-spacing:1px}}
h1{{font-size:32px;line-height:1.2;margin:18px 0 12px;overflow-wrap:anywhere}}
p{{margin:0;color:#445969}}header p{{max-width:700px;margin-bottom:28px}}
section{{background:#fff;border:1px solid #dde6e9;border-radius:12px;padding:17px 23px;margin-bottom:12px}}
section p{{font-size:14px;margin:0 0 5px;color:#49616d}}.summary{{margin-bottom:20px}}
a{{color:#075976;text-decoration:none;font-size:20px;font-weight:600;overflow-wrap:anywhere}}a:hover{{text-decoration:underline}}
</style></head><body><main><header><small>{note}   /   {host}</small><h1>{h}</h1><p>{message}</p></header>{text}{cards}</main></body></html>"#,
        host = escape(url.host_str()?),
        cards = cards.markup
    );
    Some(View { markup, note })
}
#[cfg(test)]
mod tests {
    use super::*;
    fn render(u: &str, s: &str) -> View {
        view(&Url::parse(u).unwrap(), s).unwrap()
    }
    #[test]
    fn domain_and_query_boundaries() {
        assert_eq!(
            Site::at(&Url::parse("https://www.reddit.com.example.org/").unwrap()),
            None
        );
        assert_eq!(
            Site::at(&Url::parse("http://www.youtube.com/").unwrap()),
            None
        );
        assert_eq!(
            Site::YouTube.search("a & b").unwrap().as_str(),
            "https://www.youtube.com/results?search_query=a+%26+b"
        );
        assert!(Site::Reddit.search(" ").is_none());
    }
    #[test]
    fn results_and_interstitials_differ() {
        let g = render(
            "https://www.google.com/search?q=abc",
            r#"<a href="/url?q=https%3A%2F%2Fexample.com%2Fx"><h3>Real &amp; linked</h3></a><a href="javascript:bad()"><h3>No</h3></a>"#,
        );
        assert!(
            g.markup.contains("https://example.com/x")
                && g.markup.contains("Real &amp; linked")
                && !g.markup.contains("javascript:")
        );
        let b = render(
            "https://www.google.com/search?q=a%26b",
            "<noscript>/httpservice/retry/enablejs</noscript>",
        );
        assert!(b.note.contains("unavailable") && b.markup.contains("?q=a%26b"));
        assert!(
            render("https://www.reddit.com/", "<input name=js_challenge>")
                .note
                .contains("unavailable")
        );
        assert!(
            view(
                &Url::parse("https://www.google.com/").unwrap(),
                "<form action=/search></form>"
            )
            .is_none()
        );
    }
    #[test]
    fn authentic_post_fields_only() {
        let v = render(
            "https://www.reddit.com/r/test/",
            r#"<shreddit-post post-title="A &lt;script&gt;" permalink="/r/test/comments/12/a/" subreddit-prefixed-name="r/test"></shreddit-post><shreddit-post post-title="No" permalink="https://spam.invalid"></shreddit-post>"#,
        );
        assert!(
            v.markup.contains("A &lt;script&gt;")
                && v.markup.contains("www.reddit.com/r/test/comments/12/a/")
                && !v.markup.contains("spam.invalid")
        );
        assert!(
            render(
                "https://www.instagram.com/p/test",
                "<meta property=og:description content='A &amp; B'>"
            )
            .markup
            .contains("A &amp; B")
        );
        assert!(
            view(
                &Url::parse("https://www.facebook.com/").unwrap(),
                "<form><input type=password></form>"
            )
            .is_none()
        );
    }
    #[test]
    fn safe_video_links() {
        let v = render(
            "https://www.youtube.com/results?search_query=cats",
            r#"<script>var ytInitialData = {"contents":[{"videoRenderer":{"videoId":"AbcD1234-_a","title":{"runs":[{"text":"<img src=x>"}]}}},{"videoRenderer":{"videoId":"javascript:invalid","title":{"simpleText":"Oops"}}}]};</script>"#,
        );
        assert!(
            v.markup.contains("watch?v=AbcD1234-_a")
                && v.markup.contains("&lt;img src=x&gt;")
                && !v.markup.contains("Oops")
        );
    }
}
