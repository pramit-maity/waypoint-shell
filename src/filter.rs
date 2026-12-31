//! Conservative network filtering for automatic subresources. Main navigations
//! and explicit downloads remain under the user's control.
use url::Url;
const DOMAINS: &[&str] = &[
    "doubleclick.net",
    "googlesyndication.com",
    "googleadservices.com",
    "googletagservices.com",
    "adservice.google.com",
    "google-analytics.com",
    "googletagmanager.com",
    "adnxs.com",
    "amazon-adsystem.com",
    "ads.yahoo.com",
    "ads.twitter.com",
    "ads.linkedin.com",
    "adsrvr.org",
    "taboola.com",
    "outbrain.com",
    "adroll.com",
    "rubiconproject.com",
    "casalemedia.com",
    "criteo.com",
    "criteo.net",
    "pubmatic.com",
    "openx.net",
    "smartadserver.com",
    "moatads.com",
    "scorecardresearch.com",
    "quantserve.com",
    "adsystem.com",
    "adform.net",
    "adsafeprotected.com",
    "connect.facebook.net",
    "hotjar.com",
    "clarity.ms",
    "bat.bing.com",
    "analytics.twitter.com",
    "pixel.wp.com",
    "pixel.quantserve.com",
    "stats.g.doubleclick.net",
    "adobedtm.com",
    "demdex.net",
    "ad.doubleclick.net",
    "adzerk.net",
    "ads.reddit.com",
    "adservice.google.co.in",
];
pub fn blocked(u: &Url) -> bool {
    if !matches!(u.scheme(), "https" | "http") {
        return false;
    }
    let host = u.host_str().unwrap_or("").trim_end_matches('.');
    DOMAINS
        .iter()
        .any(|d| host == *d || host.strip_suffix(d).is_some_and(|p| p.ends_with('.')))
        || u.path().split('/').any(|x| {
            matches!(
                x.to_ascii_lowercase().as_str(),
                "adsbygoogle.js"
                    | "ads.js"
                    | "adserver"
                    | "adframe"
                    | "prebid.js"
                    | "ad-banner.js"
                    | "tracking-pixel.gif"
                    | "doubleclick"
            )
        })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn domain_boundary_and_paths() {
        for s in [
            "https://a.doubleclick.net./p",
            "https://ADS.YAHOO.COM/img",
            "https://news.test/js/ads.js?rev=2",
        ] {
            assert!(blocked(&Url::parse(s).unwrap()))
        }
        for s in [
            "https://notdoubleclick.net/",
            "https://example.com/?x=doubleclick.net",
            "https://example.com/roads.js",
            "https://doubleclick.net.example.com/",
        ] {
            assert!(!blocked(&Url::parse(s).unwrap()))
        }
    }
}
