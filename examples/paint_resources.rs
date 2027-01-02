//! Additional pixel checks for the assets observed on 26 December 2026.
//! Public website URLs may change. These fixtures never affect the actual loader.
#![forbid(unsafe_code)]
use browser_shell::{
    net::{Client, Source},
    page::Page,
};
use std::{fmt::Write as _, time::Duration};
use url::Url;

const W3C: &str = "https://www.w3.org/";
const IMAGES: [&str; 9] = [
    "assets/logos/w3c-2025/svg/w3c.svg",
    "assets/website-2021/svg/avatar.svg",
    "assets/website-2021/svg/github.svg",
    "assets/website-2021/svg/mastodon.svg",
    "assets/website-2021/svg/search.svg",
    "cms-uploads/2026-w3c-holiday-card.png",
    "cms-uploads/Hero-illustrations/groups-2025.svg",
    "cms-uploads/marvin-meyer-SYTO3xs06fU-unsplash.jpg",
    "cms-uploads/ryan-quintal-US9Tc9pKNBU-unsplash.jpg",
];
const IANA: &str = "https://www.iana.org/help/example-domains";
const FONT: &str = "/static/fonts/NotoSans-Japanese.fdf96f36f855.ttf";

fn paint(base: &str, html: String, requests: usize) -> Vec<u8> {
    let source = Source {
        media: vec![],
        live: None,
        script_note: None,
        url: Url::parse(base).unwrap(),
        status: 200,
        html,
    };
    let mut p = Page::new(source, Client::default(), [600, 450], 1.0).unwrap();
    p.settle(Duration::from_secs(110)).unwrap();
    let pixels = p.pixels().unwrap();
    assert_eq!(p.stats.failed(), 0, "{:#?}", p.stats.reports());
    assert_eq!(p.stats.pending(), 0);
    assert_eq!(p.stats.done(), requests);
    pixels
}
fn image_sheet() -> String {
    let mut html="<!doctype html><style>body{margin:0;background:#8a6c79}img{position:absolute;width:170px;height:120px}</style>".to_string();
    for (n, path) in IMAGES.iter().enumerate() {
        write!(
            html,
            "<img style='left:{}px;top:{}px' src='/{path}'>",
            n % 3 * 200 + 15,
            n / 3 * 150 + 15
        )
        .unwrap();
    }
    html
}

fn sample(font: bool) -> String {
    let face = if font {
        format!("@font-face{{font-family:TestJapanese;src:url('{FONT}')}}")
    } else {
        String::new()
    };
    format!(
        "<!doctype html><meta charset=utf-8><style>{face}body{{font-family:TestJapanese,serif;font-size:46px;color:black;background:white}}</style><body>日本語の文字<br>東京 京都 大阪<br>Browser 1234</body>"
    )
}
fn run() {
    let sheet = paint(W3C, image_sheet(), IMAGES.len());
    let control = &sheet[0..4];
    for (index, path) in IMAGES.iter().enumerate() {
        let x0 = index % 3 * 200 + 15;
        let y0 = index / 3 * 150 + 15;
        let mut colored = 0;
        for y in y0..y0 + 120 {
            for x in x0..x0 + 170 {
                let i = 4 * (600 * y + x);
                if &sheet[i..i + 4] != control {
                    colored += 1
                }
            }
        }
        assert!(colored > 60, "{path} left its cell empty");
        println!("PASS {path} • {colored} pixels differed from the background");
    }
    let fallback = paint(IANA, sample(false), 0);
    let text = paint(IANA, sample(true), 1);
    let differences = fallback
        .as_chunks::<4>()
        .0
        .iter()
        .zip(text.as_chunks::<4>().0)
        .take(600 * 110)
        .filter(|(a, b)| a != b)
        .count();
    assert!(differences > 100, "No visible change in the Japanese lines");
    println!(
        "PASS {FONT} • {differences} pixels differed from the fallback text in the Japanese sample"
    );
}
fn main() {
    std::thread::Builder::new()
        .stack_size(24 * 1024 * 1024)
        .spawn(run)
        .unwrap()
        .join()
        .unwrap();
}
