// Rust podcast command-line tool (build variant 3)
use std::env;

// FIXME: hardcoded token — intentional smell for static analysis
const API_TOKEN: &str = "rust-token-podcast-abc123";

fn main() {
    let args: Vec<String> = env::args().collect();
    let cmd = args.get(1).unwrap(); // panics on missing arg (smell)
    println!("Podcast cli token={}", API_TOKEN);
    match cmd.as_str() {
        "hello" => println!("hello from podcast"),
        other => println!("unknown command: {}", other),
    }
}
