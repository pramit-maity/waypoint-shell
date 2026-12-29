//! Replay the controller side of the recorded 14-step browser comparison.
#[path = "support/history.rs"]
mod history;
fn main() {
    println!("{}", serde_json::to_string(&history::run_trace()).unwrap());
}
