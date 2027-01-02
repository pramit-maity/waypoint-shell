#![forbid(unsafe_code)]
use std::io::{self, Read};
fn worker() -> Result<(), String> {
    if std::env::args().nth(1).as_deref() != Some("--decode-v1") {
        return Err("Internal media worker".into());
    }
    browser_image::worker::restrict_media().map_err(|e| e.to_string())?;
    let mut input = io::stdin().lock();
    let start = rustium_media::word(&mut input)?;
    let mut data = vec![];
    input
        .take(rustium_media::BYTES as u64 + 1)
        .read_to_end(&mut data)
        .map_err(|e| e.to_string())?;
    let mut output = io::BufWriter::with_capacity(65536, io::stdout().lock());
    rustium_media::decode(data.into(), &mut output, start)
}
fn main() {
    if let Err(e) = worker() {
        eprintln!("{e}");
        std::process::exit(1)
    }
}
