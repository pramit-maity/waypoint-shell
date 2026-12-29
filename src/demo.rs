//! Built-in pages are local HTML fixtures. Loading them never contacts a server.
use base64::{Engine as _, engine::general_purpose::STANDARD};
use std::fmt::Write as _;
fn landscape(sea: bool) -> String {
    let (sky, haze, far, mid, near, ink) = if sea {
        (
            "#a9cdd6", "#ffbb85", "#b17d76", "#865e71", "#493e58", "#28263d",
        )
    } else {
        (
            "#75c8bf", "#ffe4a2", "#7eb2a2", "#368886", "#135c61", "#07383d",
        )
    };
    let mut art = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="1100" height="335" viewBox="0 0 1100 335" preserveAspectRatio="none">
    <defs>
    <linearGradient id="s" x1="0%" y1="0%" x2="0%" y2="100%"><stop stop-color="{sky}"/><stop offset=".54" stop-color="{haze}"/></linearGradient>
    <linearGradient id="v"><stop stop-color="{ink}"/><stop offset=".26" stop-color="{ink}" stop-opacity=".96"/><stop offset=".64" stop-color="{ink}" stop-opacity="0"/></linearGradient>
    </defs>
    <rect width="1100" height="335" fill="url(#s)"/>
    <circle cx="812" cy="108" r="77" fill="#fff6c3" opacity=".18"/>
    <circle cx="812" cy="108" r="59" fill="#fff6c3" opacity=".26"/>
    <circle cx="812" cy="108" r="44" fill="#fff6c3"/>
    <g fill="#fffae0" opacity=".68">
    <path d="M510 70h171l-30 -4 -19 0q-13 -14 -33 -7q-10 -7 -25 1l-13 6 -25 0zM887 100h149l-27 -4 -61 -5 -30 5zM712 131h100l-33 -5 -16 -2 -24 5z"/></g>
    <path fill="{far}" d="M290 125L500 80 633 144 680 118 706 132 789 174 890 122 915 126 975 86 1018 107 1100 49V335H290Z"/>
    <path fill="{mid}" d="M190 95L416 71 452 99 486 95 604 172 690 155 759 194 827 172 904 165 968 149 1100 78V335H190Z"/>
    <path fill="{near}" d="M160 124L437 133 502 158 592 184 640 187 804 243 946 190 1100 147V335H160Z"/>
    <path stroke="{ink}" stroke-width="2" fill="none" stroke-linecap="round" d="M682 80q6 -2 10 4q3 -6 10 -7M715 68q5 0 8 3q2 -6 8 -6M692 99q3 0 7 4q4 -6 9 -5"/>
    "##
    );
    if sea {
        art += r##"<path fill="#708a9c" d="M0 210H1100V335H0Z"/>
        <path fill="#ffdf9e" d="M716 212h186l-118 4 72 7 -72 4 53 7 -66 5 40 5 -20 11 -38 -10 18 -11 -51 -8 65 -6z"/>
        <path fill="#fef4d7" d="M943 189l6 -78h13l8 78z"/><path fill="#aa5443" d="M945 159h21l1 12h-23zM947 133h17l1 11h-19z"/>
        <path fill="#27283b" d="M940 111h31l-16 -13zM939 187l-44 12 -26 16h231v-44l-82 21 -40 -7z"/>
        <path fill="#ffecaf" d="M610 230l43 -71v71zM656 176l24 54h-24z"/><path fill="#25273b" d="M603 235h85l-13 10h-60z"/>"##;
    } else {
        art += r##"<path fill="#b6ded0" d="M649 241l85 -8 88 -2 65 -11 97 9 -95 19 -136 34 -66 6z"/>
        <path fill="#fff6c5" d="M763 238l66 -4 17 1 -15 3 22 2 -69 3 13 -3z"/>
        <path fill="#112f33" d="M904 182l8 -49h4l-1 49h15l-1 -49h4l8 49h-7l-12 -18 -10 18zm12 -36l6 10 6 -10zm0 28l5 -12 -5 -10zm12 -2v-19l-4 8zM899 136h45v5h-45zM902 113l20 -11 20 11zM921 92h2v14h-2z"/>
        <path fill="#153f40" d="M905 113h34v22h-34z"/><path fill="#ffd790" d="M908 116h8v9h-8zM919 116h8v9h-8zM930 116h6v9h-6z"/>"##;
    }
    write!(art,r##"<path fill="{ink}" d="M0 118L415 164 539 210 616 254 770 300 811 283 832 275 903 252 997 271 1100 251V335H0Z"/>"##).unwrap();
    if !sea {
        write!(art,r##"<path fill="{ink}" d="M719 335L811 236 862 218 878 194 910 176 960 181 1075 106 1100 67V335Z"/>"##).unwrap();
    }
    for i in 0..125 {
        let x = 369 + (i * 79) % 752;
        if (630..965).contains(&x) {
            continue;
        }
        let h = if x > 1000 {
            48 + (i * 31) % 130
        } else {
            18 + (i * 13) % 68
        };
        let y = if x < 630 {
            178 + (x - 410) * 2 / 5
        } else if sea {
            284
        } else {
            184 - (x - 970) * 2 / 5
        };
        write!(art,r##"<g transform="translate({x},{y}) scale({:.2})" fill="{ink}"><path d="M-1 8V-4L-14 -2 -8 -12 -12 -11 -6 -20 -10 -19 -4 -29 -7 -28 0 -50 7 -28 4 -29 10 -19 6 -20 12 -11 8 -12 14 -2 1 -4V8Z"/></g>"##,h as f32/50.).unwrap();
    }
    art += r#"<rect width="1100" height="335" fill="url(#v)"/></svg>"#;
    format!("data:image/svg+xml;base64,{}", STANDARD.encode(art))
}
const STYLE: &str = r#"
* {box-sizing:border-box} html{background:#f5f6f2;color:#183539;font-family:Arial,sans-serif}
body{margin:0}main{max-width:1136px;margin:0 auto;padding:36px 44px 21px}
a{text-decoration:none;color:inherit}a:hover{color:#168276}
header{display:flex;align-items:center;justify-content:space-between;margin-bottom:24px}
.brand{font-size:25px;letter-spacing:-1px;font-weight:700}.top{font-size:14px;font-weight:600;color:#346761}
.mark{display:inline-block;color:#137c70;font-size:28px;margin-right:8px}
.hero{position:relative;background:#07383d;color:#fffdf3;border-radius:22px;overflow:hidden;height:335px}
.hero img{position:absolute;right:0;top:0;width:100%;height:100%}
.copy{position:relative;padding:46px 50px}
.eyebrow{font-size:12px;font-weight:700;letter-spacing:2px;color:#a4e4ce}
h1{font-family:Georgia,serif;font-weight:normal;font-size:54px;line-height:1.03;letter-spacing:-1px;margin:20px 0 26px}
.button{background:#d9f6df;color:#0f4340;display:inline-block;padding:13px 21px;border-radius:24px;font-weight:700;font-size:14px}.button:hover{background:#ffffff}
h2{font-size:20px;margin:32px 0 16px;letter-spacing:-0.5px}
.row{display:flex;gap:14px;flex-wrap:wrap}.card{display:flex;align-items:center;flex:1;min-width:180px;background:white;border:1px solid #dce3db;border-radius:14px;padding:18px 15px}.card:hover{border-color:#258875;background:#f0faf5}
.badge{display:block;width:40px;height:40px;text-align:center;line-height:40px;border-radius:12px;background:#dcf2e9;font-weight:bold;font-size:20px;margin-right:12px}
.name{font-weight:bold;font-size:15px}.sub{font-size:12px;color:#5f7371;margin-top:4px}
.note{border-top:1px solid #d9dfd8;margin-top:34px;padding-top:19px;color:#576e69;font-size:14px;line-height:1.6}
article{max-width:690px;margin:0 auto;font-size:18px;line-height:1.65}article a,.note a{color:#147565;text-decoration:underline}article h2{font-size:27px;font-family:Georgia,serif}
@media(max-width:760px){main{padding:22px 18px}.copy{padding:55px 25px}h1{font-size:42px}.hero img{width:840px;right:-125px}.card{min-width:190px}.hero{height:305px}.brand{font-size:21px}.top{font-size:13px}}
"#;
pub fn document(path: &str) -> String {
    let (title, kicker, heading, link, cta, body) = match path {
        "/summit" => (
            "The lookout",
            "FIELD NOTES   /   01",
            "Above the<br>tree line.",
            "#route",
            "Jump to the route",
            r##"<article><h2>First light on the ridge</h2><p>The last stars fade as you cross the footbridge. Between the spruce trees, a sliver of lake catches the first light. Follow the switchbacks until the trail turns to open rock.</p><p>A fire lookout stands at the top. From its wooden steps you can see both sides of the valley, the river winding through the forest and the line of hills on the far shore.</p><h2 id="route">The route</h2><p>Begin at the lake, follow the west ridge and return through the cedar grove. The little bridge marks the halfway point.</p><p><a href="/harbor">Next stop • The harbor →</a></p><p><a href="/">Return to the start</a></p><div style="height:320px"></div></article>"##,
        ),
        "/harbor" => (
            "Harbor light",
            "FIELD NOTES   /   02",
            "The quiet<br>harbor.",
            "/summit",
            "Visit the lookout",
            r#"<article><h2>A different horizon</h2><p>A pale tower rises above the breakwater. At dusk the boats head in, leaving silver lines across the water.</p><p><a href="/">Return home</a> or <a href="/guide" target="_blank">open the field guide in a new tab</a>.</p></article>"#,
        ),
        "/guide" => (
            "Field guide",
            "WAYPOINT   /   GUIDE",
            "A few<br>shortcuts.",
            "/",
            "Back to start",
            r#"<article><h2>Getting around</h2><p>Press Ctrl + L to select the address bar. Enter a site or a phrase to search with DuckDuckGo. Use Alt + Left or Alt + Right to travel through this tab’s history.</p><p>Open a tab with Ctrl + T, close it with Ctrl + W, and reopen it with Ctrl + Shift + T. Ctrl + click a link to open it in the background. Use Ctrl + plus, minus and zero to change the page zoom.</p><h2>About this preview</h2><p>Waypoint combines twelve browser components. Open Library for bookmarks, history, downloads and settings. Right-click a web link to prepare a download. Scripts run in a separate preview worker. Use public test pages only. Avoid accounts, passwords and payments.</p><p><a href="/">Return to start</a></p></article>"#,
        ),
        _ => (
            "Start",
            "FIELD NOTES   /   01",
            "Take the<br>scenic route.",
            "/summit",
            "Explore the summit   →",
            r#"<h2>Quick links</h2><div class="row"><a class="card" href="/harbor"><span class="badge">≈</span><div><div class="name">The harbor</div><div class="sub">Offline journal</div></div></a><a class="card" href="https://en.wikipedia.org/wiki/Rust_(programming_language)"><span class="badge" style="background:#e8edfa;color:#334b76;font-family:Georgia,serif">W</span><div><div class="name">Wikipedia</div><div class="sub">Encyclopedia</div></div></a><a class="card" href="https://www.rust-lang.org/"><span class="badge" style="background:#ffeadc;color:#913c29">R</span><div><div class="name">Rust</div><div class="sub">Language</div></div></a><a class="card" href="https://developer.mozilla.org/en-US/docs/Web/HTML"><span class="badge" style="background:#ece5fc;color:#594289">&lt;/&gt;</span><div><div class="name">MDN</div><div class="sub">Web docs</div></div></a></div><div class="note">Press <b>Ctrl + L</b> to type a URL or search. &nbsp; <a href="/guide">View all shortcuts</a></div>"#,
        ),
    };
    format!(
        r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><title>{title}</title><style>{STYLE}</style></head><body><main><header><a class="brand" href="/"><span class="mark">◈</span>Waypoint</a><a class="top" href="/guide">Field guide&nbsp; ↗</a></header><div class="hero"><img src="{}" alt=""><div class="copy"><div class="eyebrow">{kicker}</div><h1>{heading}</h1><a href="{link}" class="button">{cta}</a></div></div>{body}</main></body></html>"#,
        landscape(path == "/harbor")
    )
}
