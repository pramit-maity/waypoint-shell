use crate::{Result, nav::*, net::Client, page::Page};
use std::time::Duration;
use url::Url;
pub fn run() -> Result<()> {
    let client = Client::default();
    let mut tabs = Session::default();
    let first = tabs.new_tab(true)?;
    let tab = tabs.tab_mut(first).unwrap();
    let stale = tab.visit(address("example.org")?)?;
    let t = tab.visit(address(HOME)?)?;
    if !stale.cancelled() || tab.accepts(&stale) {
        return Err("Request tracking".into());
    }
    let mut page = Page::new(client.load(&t)?, client.clone(), [1024, 640], 1.)?;
    page.settle(Duration::from_secs(8))?;
    let bytes = page.pixels()?;
    if bytes.len() != 1024 * 640 * 4
        || page.stats.failed() != 0
        || !bytes
            .as_chunks::<4>()
            .0
            .iter()
            .any(|p| p[0] < 45 && p[1] > 45)
    {
        return Err("Start page image".into());
    }
    tab.commit(&t, page.url.clone(), page.title.clone())?;
    let hit = (80..450)
        .step_by(9)
        .find_map(|y| {
            page.link_at([159., y as f32])
                .filter(|l| l.href.ends_with("/summit"))
        })
        .ok_or("Summit link")?;
    let t = tab.visit(Url::parse(&hit.href).unwrap())?;
    let mut next = Page::new(client.load(&t)?, client, [1024, 520], 1.)?;
    next.settle(Duration::from_secs(8))?;
    tab.commit(&t, next.url.clone(), next.title.clone())?;
    next.scroll(0., 120.);
    if next.offset()[1] < 100. {
        return Err("Vertical scrolling".into());
    }
    tab.save_scroll(next.offset());
    let back = tab.go(-1).ok_or("No back")?;
    if back.url.as_str() != HOME {
        return Err("Back target".into());
    }
    tab.commit(&back, back.url.clone(), page.title.clone())?;
    let f = tab.go(1).ok_or("No forward")?;
    tab.commit(&f, f.url.clone(), next.title.clone())?;
    if tab.current().unwrap().scroll[1] < 100. {
        return Err("Scroll restoration".into());
    }
    let other = tabs.new_tab(true)?;
    tabs.close(other);
    if tabs.active() != Some(first) {
        return Err("Tab selection".into());
    }
    let fonts = crate::bridge::fonts()?;
    let (w, h, glyphs) = crate::bridge::label(&fonts, "Waypoint বাংলা")?;
    if w < 30 || h < 10 || !glyphs.chunks_exact(4).any(|p| p[3] > 160) {
        return Err("Tab compositor".into());
    }
    Ok(())
}
/// This test uses only an in-memory document with no network references.
pub fn installed() -> Result<()> {
    run()?;
    use crate::live::Live;
    let url = Url::parse("https://waypoint.invalid/").unwrap();
    let (mut worker, first) = Live::start(
        &url,
        r#"<title>Wait</title><button id="b">Go</button><script>document.title="Ready";let n=0;document.getElementById("b").addEventListener("click",()=>{document.title="Click "+(++n)})</script>"#,
        Vec::new(),
        || false,
    )?;
    if !first.contains("<title>Ready</title>") {
        return Err("JavaScript startup".into());
    }
    for i in 1..=2 {
        worker.trigger(Some("#b".into()))?;
        loop {
            if let Some(html) = worker.poll()? {
                if !html.contains(&format!("<title>Click {i}</title>")) {
                    return Err("Event delivery".into());
                }
                break;
            }
            if !worker.waiting() {
                return Err("Missing event".into());
            }
            std::thread::sleep(Duration::from_millis(10))
        }
    }
    drop(worker);
    use waypoint_storage::{Batch, Op, Storage, Web};
    let mut profile = Storage::private().map_err(|e| e.to_string())?;
    let r = profile
        .apply(Batch::new(
            url.as_str(),
            vec![
                Op::Local {
                    action: Web::Set("test".into(), "ok".into()),
                },
                Op::Local {
                    action: Web::Get("test".into()),
                },
            ],
        ))
        .map_err(|e| e.to_string())?;
    if r.results[1] != "ok" {
        return Err("Private profile".into());
    }
    Ok(())
}
