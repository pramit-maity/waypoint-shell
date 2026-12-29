#![forbid(unsafe_code)]
fn main() {
    if std::env::args().nth(1).as_deref() != Some("--internal-worker-v4")
        || browser_image::worker::worker_main(false).is_err()
    {
        std::process::exit(1)
    }
}
