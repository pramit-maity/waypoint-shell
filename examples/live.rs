//! Re-run the five public-page checks against a compiled Waypoint executable.
//! Usage: cargo run --locked --example live -- <waypoint executable> <fresh directory>
#![forbid(unsafe_code)]
use serde_json::{Value, json};
use std::{
    env, fs,
    path::PathBuf,
    process::{Command, ExitCode},
};

const PAGES: [(&str, &str, u64, &str); 5] = [
    ("example", "https://example.com/", 0, "Example Domain"),
    ("rust", "https://rust-lang.org/", 13, "Rust"),
    (
        "iana",
        "https://www.iana.org/help/example-domains",
        8,
        "Example Domains",
    ),
    ("w3c", "https://www.w3.org/", 12, "W3C"),
    (
        "wiki",
        "https://en.wikipedia.org/wiki/Rust_(programming_language)",
        39,
        "Rust (programming language)",
    ),
];
fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let exe = fs::canonicalize(args.next().expect("Missing executable")).expect("Executable path");
    let output = PathBuf::from(args.next().expect("Missing output directory"));
    fs::create_dir(&output).expect("Provide a new output directory");
    let mut summary = Vec::new();
    let mut all_pass = true;
    for (name, url, minimum, title) in PAGES {
        let png = output.join(format!("{name}.png"));
        let result = Command::new(&exe)
            .args(["--snapshot", url])
            .arg(&png)
            .output()
            .expect("Could not run Waypoint");
        let mut item: Value = serde_json::from_slice(&result.stdout)
            .unwrap_or_else(|_| json!({"url":url,"error":String::from_utf8_lossy(&result.stderr)}));
        let valid_png = image::open(&png).is_ok_and(|image| {
            let p = image.to_rgba8();
            p.dimensions() == (1120, 710) && p.pixels().any(|pixel| pixel != p.get_pixel(0, 0))
        });
        let count = item["requests_finished"].as_u64().unwrap_or_default();
        let resources = item["resources"]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or_default();
        let assets_ok = resources.iter().all(|r| {
            let inline = r["url"] == "data:";
            (inline || r["status"] == 200)
                && r["bytes"].as_u64().unwrap_or_default() > 0
                && r["error"].is_null()
        });
        let has = |name: &str| {
            resources
                .iter()
                .any(|r| r["url"].as_str().unwrap_or_default().contains(name))
        };
        let expected = match name {
            "iana" => resources.iter().any(|r| {
                r["url"]
                    .as_str()
                    .unwrap_or_default()
                    .contains("NotoSans-Japanese")
                    && r["bytes"].as_u64().unwrap_or_default() > 6 * 1024 * 1024
            }),
            "w3c" => has("ryan-quintal") && has("marvin-meyer"),
            _ => true,
        };
        let retries = resources
            .iter()
            .map(|r| r["retries"].as_array().map_or(0, Vec::len))
            .sum::<usize>();
        let pass = result.status.success()
            && item["status"] == 200
            && item["title"].as_str().unwrap_or_default().contains(title)
            && valid_png
            && item["pending"] == 0
            && item["resource_failures"] == 0
            && item["resources"].is_array()
            && count >= minimum
            && count == resources.len() as u64
            && assets_ok
            && expected;
        println!(
            "{} {name}: {count} resources, {} failures, {retries} resource retries, PNG {valid_png}",
            if pass { "PASS" } else { "FAIL" },
            item["resource_failures"]
        );
        if !pass {
            eprintln!(
                "  status {}, title {}, pending {}, expected resources {expected}, error {}",
                item["status"], item["title"], item["pending"], item["error"]
            );
            for r in resources.iter().filter(|r| !r["error"].is_null()) {
                eprintln!("  {} {}", r["url"], r["error"]);
            }
        }
        item["link_count"] = json!(item["links"].as_array().map_or(0, Vec::len));
        item.as_object_mut().unwrap().remove("links");
        item["nonblank_png"] = json!(valid_png);
        item["pass"] = json!(pass);
        item["minimum_expected"] = json!(minimum);
        all_pass &= pass;
        summary.push(item);
        fs::write(
            output.join("results.json"),
            serde_json::to_vec_pretty(&summary).unwrap(),
        )
        .unwrap();
    }
    if all_pass {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
