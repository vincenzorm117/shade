//! Logs an error, to try the crate out:
//!
//!     cargo run -p unified-log --example log -- "A message"
//!     log show --last 1m --predicate 'subsystem == "unified-log.example"'

fn main() {
    let message = std::env::args().nth(1).unwrap_or_else(|| "An example".to_owned());
    unified_log::Logger::new("unified-log.example", "Example").error(&message);
}
