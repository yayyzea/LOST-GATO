pub mod game_state;
pub mod environment;

// Game shell (tanpa UI): semua aturan permainan dalam Rust murni.
pub mod bridge;
pub mod config;
pub mod map;
pub mod collision;
pub mod weather;
pub mod river;
pub mod player;
pub mod enemy;
pub mod vehicle;
pub mod analysis;
pub mod shell;

#[cfg(test)]
#[path = "tests/core_test.rs"]
mod core_tests;
