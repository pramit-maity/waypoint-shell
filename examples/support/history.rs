//! Reproduce the controller side of the browser history comparison without a window.
use browser_shell::nav::{Tab, Ticket, resolve_link};
use url::Url;
fn record(tab: &mut Tab, t: Ticket, redirect: Option<&str>, out: &mut Vec<String>) {
    let final_url = redirect.map_or_else(|| t.url.clone(), |s| resolve_link(&t.url, s).unwrap());
    tab.commit(&t, final_url, "Test".into()).unwrap();
    let url = &tab.current().unwrap().url;
    out.push(url[url::Position::BeforePath..].into());
}
pub fn run_trace() -> Vec<String> {
    let mut tab = Tab::new(1);
    let mut out = Vec::new();
    let start = tab
        .visit(Url::parse("http://localhost/a").unwrap())
        .unwrap();
    record(&mut tab, start, None, &mut out);
    for action in [
        "/b",
        "/redirect",
        "back",
        "forward",
        "#section",
        "back",
        "forward",
        "reload",
        "back",
        "back",
        "/branch?new=yes",
        "back",
        "forward",
    ] {
        let t = match action {
            "back" => tab.go(-1).unwrap(),
            "forward" => tab.go(1).unwrap(),
            "reload" => tab.reload().unwrap(),
            href => tab
                .visit(resolve_link(&tab.current().unwrap().url, href).unwrap())
                .unwrap(),
        };
        record(
            &mut tab,
            t,
            (action == "/redirect").then_some("/c"),
            &mut out,
        );
    }
    assert!(!tab.can_forward());
    out
}
