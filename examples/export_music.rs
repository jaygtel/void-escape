// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 Jay Telford

//! Writes the game's theme to void_escape_theme.wav so it can be previewed:
//!     cargo run --release --example export_music
#[path = "../src/music.rs"]
mod music;
#[path = "../src/score.rs"]
mod score;

fn main() {
    std::fs::write("void_escape_theme.wav", music::theme_wav()).expect("write wav");
    println!("wrote void_escape_theme.wav");
}
