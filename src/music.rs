// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 Jay Telford
// The artwork (art.rs) and music score (score.rs) are not covered by the AGPL:
// all rights reserved, see LICENSE-ASSETS.md.

//! Chiptune synthesiser for the game's music. It performs the score in score.rs
//! (which is all rights reserved, not AGPL) at start-up, so no audio files ship.
//!
//! Voices, in the style of 16-bit era consoles:
//! - lead: 25% pulse wave with delayed vibrato and a SNES-style echo
//! - arpeggio: quiet 12.5% pulse running through the chord tones
//! - bass: 4-bit stepped triangle bouncing between octaves
//! - drums: synthesised kick, noise snare and hi-hat
//!
//! Key of A minor, 132 BPM, 16 bars (about 29 seconds), looping seamlessly.

const RATE: u32 = 32_000;
const STEPS_PER_BAR: usize = 16;

use crate::score::{BPM, CHORDS, MELODY};

/// Frequency in Hz of a note name such as "A4", "C#5" or "Bb3".
fn note_freq(name: &str) -> f32 {
    let bytes = name.as_bytes();
    let base = match bytes[0] {
        b'C' => 0, b'D' => 2, b'E' => 4, b'F' => 5, b'G' => 7, b'A' => 9, b'B' => 11,
        _ => panic!("bad note {name}"),
    };
    let (shift, rest) = match bytes.get(1) {
        Some(b'#') => (1, &name[2..]),
        Some(b'b') => (-1, &name[2..]),
        _ => (0, &name[1..]),
    };
    let octave: i32 = rest.parse().expect("bad octave");
    let midi = (octave + 1) * 12 + base + shift;
    440.0 * 2f32.powf((midi - 69) as f32 / 12.0)
}

/// A note to render: start and length in samples, frequency.
struct Note { start: usize, len: usize, freq: f32 }

fn melody_notes(step: usize) -> Vec<Note> {
    let mut notes: Vec<Note> = Vec::new();
    for (bar, line) in MELODY.iter().enumerate() {
        let tokens: Vec<&str> = line.split_whitespace().collect();
        assert_eq!(tokens.len(), STEPS_PER_BAR, "melody bar {} needs 16 slots", bar + 1);
        for (i, tok) in tokens.iter().enumerate() {
            let at = (bar * STEPS_PER_BAR + i) * step;
            match *tok {
                "-" => if let Some(last) = notes.last_mut() {
                    if last.start + last.len == at { last.len += step; }
                },
                "." => {}
                name => notes.push(Note { start: at, len: step, freq: note_freq(name) }),
            }
        }
    }
    notes
}

/// Attack / decay / sustain / release envelope.
fn envelope(t: usize, len: usize, attack: f32, decay: f32, sustain: f32, release: f32) -> f32 {
    let (t, len) = (t as f32 / RATE as f32, len as f32 / RATE as f32);
    let level = if t < attack { t / attack }
        else if t < attack + decay { 1.0 - (1.0 - sustain) * (t - attack) / decay }
        else { sustain };
    if t > len { (level * (1.0 - (t - len) / release)).max(0.0) } else { level }
}

/// Pulse wave shifted so it averages to zero (real hardware filters out the offset).
fn pulse(phase: f32, duty: f32) -> f32 {
    (if phase.fract() < duty { 1.0 } else { -1.0 }) - (2.0 * duty - 1.0)
}

/// Triangle quantised to 16 levels, like the 4-bit triangle channel of older consoles.
fn stepped_triangle(phase: f32) -> f32 {
    let p = phase.fract();
    let tri = if p < 0.5 { p * 4.0 - 1.0 } else { 3.0 - p * 4.0 };
    ((tri * 7.5).round()) / 7.5
}

/// Adds one note into a looping buffer, wrapping any tail past the end to the start.
fn add_note(buf: &mut [f32], note: &Note, release: f32, voice: impl Fn(usize, f32) -> f32) {
    let total = note.len + (release * RATE as f32) as usize;
    let n = buf.len();
    for t in 0..total {
        let phase = note.freq * t as f32 / RATE as f32;
        buf[(note.start + t) % n] += voice(t, phase);
    }
}

/// Small deterministic noise source (a 15-bit LFSR, as in old sound chips).
struct Lfsr(u16);
impl Lfsr {
    fn next(&mut self) -> f32 {
        let bit = (self.0 ^ (self.0 >> 1)) & 1;
        self.0 = (self.0 >> 1) | (bit << 14);
        if self.0 & 1 == 1 { 1.0 } else { -1.0 }
    }
}

/// Renders the loop and returns it as a 16-bit mono WAV file.
pub fn theme_wav() -> Vec<u8> {
    let step = (RATE as f32 * 60.0 / BPM / 4.0).round() as usize;
    let len = step * STEPS_PER_BAR * MELODY.len();
    let mut lead = vec![0.0f32; len];
    let mut back = vec![0.0f32; len];

    // Lead: 25% pulse, vibrato fading in after 150 ms on held notes.
    for note in melody_notes(step) {
        add_note(&mut lead, &note, 0.06, |t, phase| {
            let secs = t as f32 / RATE as f32;
            let vib = if secs > 0.15 { ((secs - 0.15) * 6.0).min(1.0) * 0.004 * (secs * 5.5 * std::f32::consts::TAU).sin() } else { 0.0 };
            pulse(phase * (1.0 + vib), 0.25) * envelope(t, note.len, 0.004, 0.12, 0.55, 0.06) * 0.30
        });
    }

    for (bar, (root, arp)) in CHORDS.iter().enumerate() {
        let bar_start = bar * STEPS_PER_BAR * step;
        // Arpeggio: 12.5% pulse, one chord tone per sixteenth.
        for i in 0..STEPS_PER_BAR {
            let note = Note { start: bar_start + i * step, len: step * 3 / 4, freq: note_freq(arp[i % 4]) };
            add_note(&mut lead, &note, 0.02, |t, phase| {
                pulse(phase, 0.125) * envelope(t, note.len, 0.002, 0.05, 0.4, 0.02) * 0.09
            });
        }
        // Bass: stepped triangle on eighth notes, bouncing between root and octave.
        let root_f = note_freq(root);
        for i in 0..8 {
            let freq = if i % 2 == 0 { root_f } else { root_f * 2.0 };
            let note = Note { start: bar_start + i * 2 * step, len: step * 2 - step / 4, freq };
            add_note(&mut back, &note, 0.01, |t, phase| {
                stepped_triangle(phase) * envelope(t, note.len, 0.002, 0.05, 0.8, 0.01) * 0.42
            });
        }
    }

    // Drums. The B section (bars 9-16) adds an extra kick and busier hi-hats.
    let mut noise = Lfsr(0x5a5a);
    for s in 0..MELODY.len() * STEPS_PER_BAR {
        let (bar, i) = (s / STEPS_PER_BAR, s % STEPS_PER_BAR);
        let at = s * step;
        let b_section = bar >= 8;
        let fill = bar == 15 && i >= 12;
        if i == 0 || i == 8 || (b_section && i == 10) {
            for t in 0..(0.16 * RATE as f32) as usize {
                let secs = t as f32 / RATE as f32;
                // Pitch falls quickly from 160 Hz to 50 Hz.
                let phase = (50.0 * secs + 110.0 * (1.0 - (-secs * 30.0).exp()) / 30.0) * std::f32::consts::TAU;
                back[(at + t) % len] += phase.sin() * (-secs * 18.0).exp() * 0.55;
            }
        }
        if i == 4 || i == 12 || fill {
            let amp = if fill { 0.22 } else { 0.3 };
            for t in 0..(0.14 * RATE as f32) as usize {
                let secs = t as f32 / RATE as f32;
                let tone = (secs * 190.0 * std::f32::consts::TAU).sin() * (-secs * 40.0).exp();
                back[(at + t) % len] += (noise.next() * 0.8 * (-secs * 22.0).exp() + tone * 0.5) * amp;
            }
        }
        if i % 2 == 0 || b_section {
            let amp = if i % 4 == 2 { 0.10 } else { 0.06 };
            let mut prev = 0.0;
            for t in 0..(0.03 * RATE as f32) as usize {
                let secs = t as f32 / RATE as f32;
                let n = noise.next();
                back[(at + t) % len] += (n - prev) * 0.5 * (-secs * 120.0).exp() * amp;
                prev = n;
            }
        }
    }

    // SNES-style echo on the melodic voices: a dotted-eighth delay with feedback.
    // It runs over the loop twice so the echo tail carries round the loop seamlessly.
    let delay = step * 3;
    let mut wet = vec![0.0f32; len];
    for _ in 0..2 {
        for i in 0..len {
            wet[i] = lead[i] + wet[(i + len - delay) % len] * 0.38;
        }
    }

    // Mix, soften peaks and convert to 16-bit samples.
    let mut mix: Vec<f32> = (0..len).map(|i| (back[i] + lead[i] * 0.75 + (wet[i] - lead[i]) * 0.55).tanh()).collect();
    // DC-blocking high-pass, run over the loop twice so its state carries across the seam.
    let (mut prev_in, mut prev_out) = (0.0f32, 0.0f32);
    for pass in 0..2 {
        for i in 0..len {
            let out = mix[i] - prev_in + 0.995 * prev_out;
            prev_in = mix[i];
            prev_out = out;
            if pass == 1 { mix[i] = out; }
        }
    }
    let peak = mix.iter().fold(0.0f32, |m, v| m.max(v.abs())).max(1e-6);
    for v in mix.iter_mut() { *v *= 0.85 / peak; }

    let mut wav = Vec::with_capacity(44 + len * 2);
    let data_len = (len * 2) as u32;
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_len).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes()); // PCM
    wav.extend_from_slice(&1u16.to_le_bytes()); // mono
    wav.extend_from_slice(&RATE.to_le_bytes());
    wav.extend_from_slice(&(RATE * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_len.to_le_bytes());
    for v in mix {
        wav.extend_from_slice(&((v * 32767.0) as i16).to_le_bytes());
    }
    wav
}
