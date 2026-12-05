// Copyright (C) 2026 Jay Telford. All rights reserved.
//
// SPDX-License-Identifier: LicenseRef-VoidEscape-Assets
//
// This file is original music from Void Escape. It is NOT covered by the GNU AGPL
// that applies to the game's code. No licence is granted to copy, modify or
// distribute it; see LICENSE-ASSETS.md.

//! "Void Escape Theme": the musical score (melody, harmony and tempo).
//! Pure data; the synthesiser that performs it lives in music.rs.

/// Tempo in beats per minute.
pub const BPM: f32 = 132.0;

/// One bar of melody per string: 16 sixteenth-note slots separated by spaces.
/// A note name starts a note, "-" holds the previous note, "." is a rest.
pub const MELODY: [&str; 16] = [
    // A section
    "E5 - - . E5 - D5 - C5 - - - A4 - B4 -",
    "C5 - - - A4 - - - F4 - G4 - A4 - - -",
    "G4 - - . G4 - C5 - E5 - - - D5 - C5 -",
    "D5 - - - - - B4 - G4 - - - . . . .",
    "E5 - - . E5 - G5 - A5 - - - G5 - E5 -",
    "F5 - - - E5 - C5 - A4 - - - C5 - - -",
    "D5 - - - F5 - - - A5 - G5 - F5 - D5 -",
    "E5 - - - B4 - G#4 - B4 - - - E5 - - -",
    // B section
    "A5 - - - G5 - F5 - E5 - F5 - - - C5 -",
    "D5 - - - B4 - - - D5 - G5 - - - F5 -",
    "E5 - - - G5 - - - B5 - - - A5 - G5 -",
    "A5 - - - - - - - E5 - - - A4 - - -",
    "C5 - F5 - A5 - - - G5 - F5 - E5 - C5 -",
    "D5 - G5 - B5 - - - A5 - G5 - D5 - - -",
    "G#5 - - - - - E5 - B4 - - - D5 - - -",
    "E5 - D5 - C5 - B4 - G#4 - - - . . . .",
];

/// Chord for each bar: root note for the bass, then the arpeggio tones.
pub const CHORDS: [(&str, [&str; 4]); 16] = [
    ("A2", ["A3", "C4", "E4", "A4"]),  // Am
    ("F2", ["F3", "A3", "C4", "F4"]),  // F
    ("C3", ["C4", "E4", "G4", "C5"]),  // C
    ("G2", ["G3", "B3", "D4", "G4"]),  // G
    ("A2", ["A3", "C4", "E4", "A4"]),  // Am
    ("F2", ["F3", "A3", "C4", "F4"]),  // F
    ("D2", ["D3", "F3", "A3", "D4"]),  // Dm
    ("E2", ["E3", "G#3", "B3", "E4"]), // E
    ("F2", ["F3", "A3", "C4", "F4"]),  // F
    ("G2", ["G3", "B3", "D4", "G4"]),  // G
    ("E2", ["E3", "G3", "B3", "E4"]),  // Em
    ("A2", ["A3", "C4", "E4", "A4"]),  // Am
    ("F2", ["F3", "A3", "C4", "F4"]),  // F
    ("G2", ["G3", "B3", "D4", "G4"]),  // G
    ("E2", ["E3", "G#3", "B3", "E4"]), // E
    ("E2", ["E3", "G#3", "B3", "D4"]), // E7
];
