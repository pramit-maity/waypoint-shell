//! Adapters between the independent parser, styling, imaging and display engines.
use crate::Result;
use browser_css::{Element, Stylesheet};
use browser_dom::{Document, Kind, ParseOptions};
use std::time::Duration;

pub struct Parsed {
    pub markup: String,
    pub title: String,
    pub canvas: [u8; 4],
    pub rules: usize,
    pub nodes: usize,
}
fn root_style(doc: &Document, width: f64) -> Option<([u8; 4], usize)> {
    // The canvas under the page is derived from the author style of the root
    // and body. Full descendants and external styles are resolved by Stylo.
    let mut css = String::new();
    for id in doc.by_tag("style").take(64) {
        let n = doc.node(id);
        if n.attribute("media").is_some() {
            continue;
        }
        let block = doc.text_content(id);
        if css.len() + block.len() > 256 * 1024 {
            break;
        }
        css.push_str(&block);
        css.push('\n');
    }
    let sheet = Stylesheet::parse(&css);
    let mut roots = vec![];
    for (id, tag) in [(doc.html(), "html"), (doc.body(), "body")] {
        let mut el = Element::new(tag);
        if let Kind::Element { attributes, .. } = &doc.node(id).kind {
            el.attributes = attributes.clone()
        }
        if tag == "body" {
            el.parent = Some(0)
        }
        roots.push(el);
    }
    let styles = sheet.compute(&roots, width).ok()?;
    let mut bg = [255; 4];
    for style in &styles.elements {
        if let Some(name) = style.properties.get("background-color")
            && let Ok(c) = browser_text::color(name)
            && c[3] == 255
        {
            bg = c;
            break;
        }
    }
    Some((bg, sheet.rules.len()))
}
pub fn parse(html: &str, width: f64, scripted: bool) -> Result<Parsed> {
    let doc = ParseOptions {
        scripting: scripted,
        ..Default::default()
    }
    .parse(html)
    .map_err(|e| e.to_string())?;
    if doc.len() > 60_000 {
        return Err("Document exceeds 60,000 nodes".into());
    }
    let mut todo = vec![(doc.root(), 0)];
    while let Some((id, depth)) = todo.pop() {
        if depth > 256 {
            return Err("Document nesting exceeds the preview limit".into());
        }
        todo.extend(doc.node(id).children.iter().map(|id| (*id, depth + 1)));
    }
    let (canvas, rules) =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| root_style(&doc, width)))
            .ok()
            .flatten()
            .unwrap_or(([255; 4], 0));
    Ok(Parsed {
        markup: doc.to_html(),
        title: doc.title().unwrap_or_default(),
        canvas,
        rules,
        nodes: doc.len(),
    })
}
pub fn decode_asset(data: Vec<u8>, media: &str) -> Result<(Vec<u8>, usize)> {
    if !media.starts_with("image/") && image::guess_format(&data).is_err() {
        return Ok((data, 0));
    }
    let opt = browser_image::Options {
        first_only: true,
        limits: browser_image::Limits {
            max_side: 12000,
            max_pixels: 12_000_000,
            max_output: 48_000_000,
            ..Default::default()
        },
        ..Default::default()
    };
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut exe = me.with_file_name(if cfg!(windows) {
        "waypoint-image.exe"
    } else {
        "waypoint-image"
    });
    if exe.parent().is_some_and(|p| p.ends_with("deps")) {
        exe = exe
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join(exe.file_name().unwrap())
    }
    if let Some(build) = me
        .ancestors()
        .nth(3)
        .filter(|p| p.ends_with("build/browser-shell"))
    {
        exe = build
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join(exe.file_name().unwrap());
    }
    let image = browser_image::decode_isolated(&exe, &data, opt, Duration::from_secs(8))
        .map_err(|e| format!("Image worker • {e}"))?;
    let mut png = Vec::new();
    image
        .frames
        .first()
        .ok_or("Empty frame")?
        .write_png(&mut png)
        .map_err(|e| e.to_string())?;
    Ok((png, image.width as usize * image.height as usize))
}
/// A transparent, text-shaped tab label. Keep these textures until the title changes.
pub fn label(book: &browser_text::FontBook, title: &str) -> Result<(usize, usize, Vec<u8>)> {
    use browser_compositor::{Assets, Compositor, Layer, Scene, Tiles};
    let style = browser_text::Style {
        size: 26.,
        color: [255; 4],
        wrap: false,
        ..Default::default()
    };
    let line = title
        .chars()
        .filter(|c| !c.is_control())
        .take(48)
        .collect::<String>();
    let layout = book.layout(&line, &style)?;
    let img = browser_text::Renderer::default().render(book, &layout, 1, [0; 4])?;
    let (w, h) = (img.width(), img.height());
    let mut assets = Assets::default();
    assets.rgba8("type", w, h, img.rgba())?;
    let layer = Layer {
        id: "caption".into(),
        image: Some("type".into()),
        rect: [0., 0., w as f32, h as f32],
        ..Default::default()
    };
    let scene = Scene {
        width: w,
        height: h,
        layers: vec![layer],
        background: "#00000000".into(),
        ..Default::default()
    };
    let plan = Compositor::new(scene.prepare(&assets)?).plan()?;
    let mut tiles = Tiles::default();
    tiles.update(&plan)?;
    let mask = tiles
        .working_pixels()
        .iter()
        .flat_map(|v| [255, 255, 255, (v.w * 255.).round() as u8])
        .collect();
    Ok((w as usize, h as usize, mask))
}
pub fn fonts() -> Result<browser_text::FontBook> {
    let mut b = browser_text::FontBook::default();
    for bytes in [
        include_bytes!("../../browser-text/fonts/NotoSans-Regular.ttf").as_slice(),
        include_bytes!("../../browser-text/fonts/NotoSansBengali-Regular.ttf").as_slice(),
        include_bytes!("../../browser-text/fonts/NotoSansDevanagari-Regular.ttf").as_slice(),
        include_bytes!("../../browser-text/fonts/NotoSansArabic-Regular.ttf").as_slice(),
    ] {
        b.add_bytes(bytes.to_vec())?;
    }
    Ok(b)
}
