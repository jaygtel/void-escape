// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 Jay Telford
// The artwork (art.rs) and music score (score.rs) are not covered by the AGPL:
// all rights reserved, see LICENSE-ASSETS.md.

use macroquad::audio::{load_sound_from_bytes, play_sound, set_sound_volume, PlaySoundParams, Sound};
use macroquad::prelude::*;
use std::f32::consts::TAU;

mod art;
mod music;
mod score;

use art::glyph;

const MUSIC_VOLUME: f32 = 0.45;

const W: f32 = 320.0;
const H: f32 = 180.0;
const TILE: f32 = 16.0;
const COLS: usize = 20;
const ROWS: usize = 11;
const MAP: [&str; ROWS] = [
    "####################",
    "#....#.............#",
    "#.##.#.#####.###.#.#",
    "#....#.....#...#.#.#",
    "####.#####.#.#.#.###",
    "#........#.#.#.....#",
    "#.######.#.#.#######",
    "#......#...#.......#",
    "#.####.#####.####.##",
    "#.................P#",
    "####################",
];

/// Half the size of a character's body. Sprites are 16x16, exactly one tile, so a body
/// just under 8 px either side of its centre fits a corridor without touching the walls.
const BODY: f32 = 7.99;
const PLAYER_SPEED: f32 = 54.0;
const ROBOT_SPEED: f32 = 24.0;

#[derive(Clone, Copy)]
struct Enemy {
    pos: Vec2,
    /// Centre of the tile the robot is walking to. Robots only ever move between
    /// the centres of neighbouring floor tiles, so they stay inside the corridors.
    target: Vec2,
    hp: i32,
    attack_clock: f32,
    dying: f32,
    active: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum GameState { Playing, Won }

fn window_conf() -> Conf {
    Conf {
        window_title: "Void Escape".to_owned(),
        window_width: 960,
        window_height: 540,
        high_dpi: false,
        ..Default::default()
    }
}

/// Tile coordinates of the portal, read from the 'P' in the map.
fn portal_tile() -> (usize, usize) {
    for (y, line) in MAP.iter().enumerate() {
        if let Some(x) = line.find('P') {
            return (x, y);
        }
    }
    panic!("map has no portal");
}

/// Centre of a map tile in pixels.
fn tile_centre(tx: usize, ty: usize) -> Vec2 {
    vec2(tx as f32 * TILE + TILE / 2.0, ty as f32 * TILE + TILE / 2.0)
}

/// The tile a point is in.
fn tile_of(p: Vec2) -> (usize, usize) {
    ((p.x / TILE).floor() as usize, (p.y / TILE).floor() as usize)
}

fn is_floor(tx: isize, ty: isize) -> bool {
    tx >= 0 && ty >= 0 && (tx as usize) < COLS && (ty as usize) < ROWS
        && MAP[ty as usize].as_bytes()[tx as usize] != b'#'
}

/// Three robots, each starting in the middle of a floor tile.
fn spawn_enemies() -> [Enemy; 3] {
    let robot = |tx, ty| {
        let pos = tile_centre(tx, ty);
        Enemy { pos, target: pos, hp: 3, attack_clock: 0.0, dying: 0.0, active: true }
    };
    [robot(6, 3), robot(12, 5), robot(8, 7)]
}

fn wall_at(px: f32, py: f32) -> bool {
    !is_floor((px / TILE).floor() as isize, (py / TILE).floor() as isize)
}

/// True when a whole one-tile-sized body centred here is on floor.
fn can_stand(pos: Vec2) -> bool {
    !wall_at(pos.x-BODY, pos.y-BODY) && !wall_at(pos.x+BODY, pos.y-BODY)
        && !wall_at(pos.x-BODY, pos.y+BODY) && !wall_at(pos.x+BODY, pos.y+BODY)
}

/// True when two one-tile bodies centred at `a` and `b` overlap.
fn bodies_overlap(a: Vec2, b: Vec2) -> bool {
    (a.x - b.x).abs() < BODY*2.0 && (a.y - b.y).abs() < BODY*2.0
}

/// The tiles a one-tile body centred here is touching (up to four while it moves).
fn touched_tiles(p: Vec2) -> [(usize, usize); 4] {
    [tile_of(p + vec2(-BODY, -BODY)), tile_of(p + vec2(BODY, -BODY)),
     tile_of(p + vec2(-BODY, BODY)), tile_of(p + vec2(BODY, BODY))]
}

/// Moves the player along one axis without entering a wall or a robot. `blockers` are
/// the bodies that are solid this frame: each robot, plus the tile it is walking into.
///
/// A one-tile body only fits a corridor when it is lined up with it, so when the way is
/// blocked but the corridor ahead is open, the player is eased onto the corridor's centre
/// line instead of stopping dead. Otherwise the player stops flush against what is in
/// the way.
fn slide_axis(pos: &mut Vec2, horizontal: bool, dir: f32, dist: f32, blockers: &[Vec2]) {
    let current = *pos;
    // A blocker never lets the player overlap it more, but never traps them either.
    let free = |p: Vec2| can_stand(p) && blockers.iter().all(|&b| !bodies_overlap(p, b)
        || (bodies_overlap(current, b) && p.distance(b) > current.distance(b)));
    let unit = if horizontal { vec2(dir, 0.0) } else { vec2(0.0, dir) };
    if free(current + unit*dist) {
        *pos = current + unit*dist;
        return;
    }
    // Corner assist: nearest corridor centre line across the direction of travel.
    let across = if horizontal { current.y } else { current.x };
    let lane = ((across - TILE/2.0) / TILE).round() * TILE + TILE/2.0;
    let lined_up = if horizontal { vec2(current.x + dir, lane) } else { vec2(lane, current.y + dir) };
    if (across - lane).abs() >= 0.001 && free(lined_up) {
        let nudge = (lane - across).clamp(-dist, dist);
        let eased = if horizontal { vec2(current.x, current.y + nudge) } else { vec2(current.x + nudge, current.y) };
        if free(eased) { *pos = eased; }
        return;
    }
    // Stop flush: take the largest part of this step that is still free.
    let (mut moved, mut part) = (0.0, dist);
    for _ in 0..12 {
        part *= 0.5;
        if free(current + unit*(moved + part)) { moved += part; }
    }
    *pos = current + unit*moved;
}

/// Steps from every floor tile to the goal tile, walking through corridors.
fn distance_field(goal: (usize, usize)) -> [[u16; COLS]; ROWS] {
    let mut field = [[u16::MAX; COLS]; ROWS];
    let mut queue = std::collections::VecDeque::new();
    field[goal.1][goal.0] = 0;
    queue.push_back(goal);
    while let Some((x, y)) = queue.pop_front() {
        for (dx, dy) in [(1isize, 0isize), (-1, 0), (0, 1), (0, -1)] {
            let (nx, ny) = (x as isize + dx, y as isize + dy);
            if is_floor(nx, ny) && field[ny as usize][nx as usize] == u16::MAX {
                field[ny as usize][nx as usize] = field[y][x] + 1;
                queue.push_back((nx as usize, ny as usize));
            }
        }
    }
    field
}

/// An art palette colour as a macroquad colour.
fn rgb((r, g, b): art::Rgb) -> Color {
    Color::from_rgba(r, g, b, 255)
}

/// Draws an 8x8 pattern at 2x scale. Rows below `clip_bottom` are not drawn, which
/// lets a defeated robot sink into the floor without spilling out of its tile.
fn draw_pixel_sprite(sprite: &[&str; 8], x: f32, y: f32, tint: Color, clip_bottom: f32) {
    let scale = 2.0;
    for (row, line) in sprite.iter().enumerate() {
        let py = y + row as f32*scale;
        if py + scale > clip_bottom + 0.01 { continue; }
        for (col, ch) in line.chars().enumerate() {
            let Some(&(_, colour)) = art::SPRITE_PALETTE.iter().find(|(key, _)| *key == ch) else { continue };
            let base = rgb(colour);
            draw_rectangle(x + col as f32*scale, py, scale, scale,
                Color::new(base.r*tint.r, base.g*tint.g, base.b*tint.b, base.a*tint.a));
        }
    }
}

fn draw_maze() {
    let (floor_a, floor_b, wall) = (rgb(art::FLOOR_A), rgb(art::FLOOR_B), rgb(art::WALL));
    for (y, line) in MAP.iter().enumerate() {
        for (x, cell) in line.chars().enumerate() {
            let px = x as f32*TILE;
            let py = y as f32*TILE;
            draw_rectangle(px, py, TILE, TILE, if (x+y)%2 == 0 {floor_a} else {floor_b});
            if cell == '#' {
                draw_rectangle(px, py, TILE, TILE, wall);
                draw_rectangle(px+2.0, py+2.0, 12.0, 12.0, rgb(art::WALL_FACE));
                draw_rectangle(px, py, TILE, 2.0, rgb(art::WALL_TOP));
            }
        }
    }
}

/// A swirling void gate drawn pixel by pixel inside its tile: a rune-ringed oval frame
/// around spiral arms that turn inwards, shaded with a small purple palette and ordered
/// dithering, and stepped at 12 frames a second like a hand-animated 16-bit sprite.
fn draw_portal(time: f32) {
    const BAYER: [[f32; 4]; 4] = [
        [0.0, 8.0, 2.0, 10.0], [12.0, 4.0, 14.0, 6.0], [3.0, 11.0, 1.0, 9.0], [15.0, 7.0, 13.0, 5.0],
    ];
    let (tx, ty) = portal_tile();
    let (ox, oy) = (tx as f32*TILE, ty as f32*TILE);
    let t = (time*12.0).floor() / 12.0;

    for py in 0..16 {
        for px in 0..16 {
            let dx = (px as f32 + 0.5 - 8.0) / 7.5;
            let dy = (py as f32 + 0.5 - 8.0) / 8.0;
            let r = (dx*dx + dy*dy).sqrt();
            if r > 1.0 { continue; }
            let angle = dy.atan2(dx);
            let colour = if r > 0.83 {
                // Frame: alternating rune stones that creep round the rim.
                let seg = ((angle / TAU * 10.0 + t*0.8).floor() as i32).rem_euclid(2);
                if seg == 0 { rgb(art::RUNE_DARK) } else { rgb(art::RUNE_LIGHT) }
            } else if r < 0.16 {
                rgb(art::VOID_SHADES[5])
            } else {
                // Three spiral arms; brighter towards the centre, dithered between shades.
                let swirl = (angle*3.0 + r*10.0 - t*7.0).sin()*0.5 + 0.5;
                let level = swirl*2.4 + (1.0 - r)*2.2 + BAYER[py % 4][px % 4] / 16.0 - 0.5;
                rgb(art::VOID_SHADES[(level.floor().max(0.0) as usize).min(4)])
            };
            draw_rectangle(ox + px as f32, oy + py as f32, 1.0, 1.0, colour);
        }
    }
    // Specks of light being pulled into the gate.
    for k in 0..3 {
        let phase = (t*0.9 + k as f32 / 3.0).fract();
        let a = phase*TAU*1.5 + k as f32*2.1;
        let rr = 0.78*(1.0 - phase);
        let sx = (8.0 + a.cos()*7.5*rr).floor();
        let sy = (8.0 + a.sin()*8.0*rr).floor();
        draw_rectangle(ox + sx, oy + sy, 1.0, 1.0, rgb(art::VOID_SPARK));
    }
}

/// Width in pixels of a line of pixel text (6 px per character including spacing).
fn text_width(text: &str, scale: f32) -> f32 {
    (text.chars().count() as f32 * 6.0 - 1.0) * scale
}

/// Draws pixel text with a dark drop shadow so it reads over any background.
/// Returns the x position just after the text, for drawing coloured runs in a row.
fn draw_pixel_text(text: &str, x: f32, y: f32, scale: f32, colour: Color) -> f32 {
    let shadow = Color::from_rgba(0, 0, 0, 200);
    for (offset, tint) in [(scale, shadow), (0.0, colour)] {
        for (i, c) in text.chars().enumerate() {
            let gx = x + i as f32 * 6.0 * scale;
            for (row, bits) in glyph(c.to_ascii_uppercase()).iter().enumerate() {
                for col in 0..5 {
                    if bits & (0b10000 >> col) != 0 {
                        draw_rectangle(gx + col as f32*scale + offset, y + row as f32*scale + offset,
                            scale, scale, tint);
                    }
                }
            }
        }
    }
    x + (text.chars().count() as f32 * 6.0) * scale
}

/// Draws a line made of differently coloured runs, e.g. key names highlighted.
fn draw_pixel_runs(runs: &[(&str, Color)], x: f32, y: f32) {
    let mut cx = x;
    for (text, colour) in runs {
        cx = draw_pixel_text(text, cx, y, 1.0, *colour);
    }
}

fn runs_width(runs: &[(&str, Color)]) -> f32 {
    text_width(&runs.iter().map(|r| r.0).collect::<String>(), 1.0)
}

fn main() {
    macroquad::Window::from_config(window_conf(), async_main());
}

async fn async_main() {
    let target = render_target(W as u32, H as u32);
    target.texture.set_filter(FilterMode::Nearest);

    let start = tile_centre(1, 1);
    let mut player = start;
    let mut facing = vec2(1.0, 0.0);
    let mut enemies = spawn_enemies();
    let mut attack_timer = 0.0;
    let mut attack_cooldown = 0.0;
    let mut elapsed = 0.0;
    let mut state = GameState::Playing;

    // The theme is synthesised once at start-up. If audio is unavailable the game
    // simply runs silently.
    let theme: Option<Sound> = load_sound_from_bytes(&music::theme_wav()).await.ok();
    // Browsers only allow sound after the player interacts with the page, so the music
    // starts on the first key press (whichever key it is). After that, M mutes and unmutes it.
    let mut music_started = false;
    let mut music_muted = false;

    loop {
        let dt = get_frame_time().min(0.05);

        if let Some(theme) = &theme {
            if !music_started {
                // Nothing is playing yet: any key, including M, starts the music now.
                if get_last_key_pressed().is_some() {
                    play_sound(theme, PlaySoundParams { looped: true, volume: MUSIC_VOLUME });
                    music_started = true;
                }
            } else if is_key_pressed(KeyCode::M) {
                // Playing: M switches the sound off and on again straight away.
                music_muted = !music_muted;
                set_sound_volume(theme, if music_muted { 0.0 } else { MUSIC_VOLUME });
            }
        }
        elapsed += dt;
        attack_timer = (attack_timer - dt).max(0.0);
        attack_cooldown = (attack_cooldown - dt).max(0.0);

        if state == GameState::Playing {
            let mut movement = Vec2::ZERO;
            if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) { movement.y -= 1.0; }
            if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) { movement.y += 1.0; }
            if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) { movement.x -= 1.0; }
            if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) { movement.x += 1.0; }
            if movement.length_squared() > 0.0 {
                movement = movement.normalize();
                facing = movement;
                let dist = PLAYER_SPEED * dt;
                // Robots are solid, and so is the tile each one is walking into.
                let blockers: Vec<Vec2> = enemies.iter().filter(|e| e.active)
                    .flat_map(|e| [e.pos, e.target]).collect();
                if movement.x != 0.0 { slide_axis(&mut player, true, movement.x.signum(), dist*movement.x.abs(), &blockers); }
                if movement.y != 0.0 { slide_axis(&mut player, false, movement.y.signum(), dist*movement.y.abs(), &blockers); }
            }

            if is_key_pressed(KeyCode::Space) && attack_cooldown <= 0.0 {
                attack_timer = 0.18;
                attack_cooldown = 0.38;
                for enemy in enemies.iter_mut().filter(|e| e.active && e.dying <= 0.0) {
                    let offset = enemy.pos - player;
                    let distance = offset.length();
                    if distance < 25.0 && (distance < 0.01 || offset.normalize().dot(facing) > 0.05) {
                        enemy.hp -= 1;
                        if enemy.hp <= 0 { enemy.dying = 0.65; }
                    }
                }
            }

            // Robots follow the corridors towards the cat one tile at a time. They never
            // step onto a tile the cat is touching or a tile another robot is using, so the
            // cat and robots never share a tile and robots line up instead of piling on top
            // of each other. Their attacks are only for show.
            let player_tile = tile_of(player);
            let cat_tiles = touched_tiles(player);
            let field = distance_field(player_tile);
            for i in 0..enemies.len() {
                if !enemies[i].active { continue; }
                if enemies[i].dying > 0.0 {
                    enemies[i].dying -= dt;
                    if enemies[i].dying <= 0.0 { enemies[i].active = false; }
                    continue;
                }
                enemies[i].attack_clock += dt;
                if enemies[i].pos.distance(enemies[i].target) < 0.01 && enemies[i].pos.distance(player) > 17.0 {
                    let (cx, cy) = tile_of(enemies[i].pos);
                    let taken = |tile: (usize, usize)| cat_tiles.contains(&tile) || enemies.iter().enumerate().any(|(j, e)|
                        j != i && e.active && (touched_tiles(e.pos).contains(&tile) || tile_of(e.target) == tile));
                    let mut best: Option<(usize, usize)> = None;
                    for (dx, dy) in [(1isize, 0isize), (-1, 0), (0, 1), (0, -1)] {
                        let (nx, ny) = (cx as isize + dx, cy as isize + dy);
                        if !is_floor(nx, ny) { continue; }
                        let n = (nx as usize, ny as usize);
                        if field[n.1][n.0] < field[cy][cx] && !taken(n)
                            && best.map_or(true, |b| field[n.1][n.0] < field[b.1][b.0]) {
                            best = Some(n);
                        }
                    }
                    if let Some((nx, ny)) = best { enemies[i].target = tile_centre(nx, ny); }
                }
                let e = &mut enemies[i];
                let to_target = e.target - e.pos;
                let step = ROBOT_SPEED * dt;
                e.pos = if to_target.length() <= step { e.target } else { e.pos + to_target.normalize()*step };
            }

            // The portal is the exit; enemies do not have to be defeated to escape.
            let (ptx, pty) = portal_tile();
            if player.distance(tile_centre(ptx, pty)) < 10.0 {
                state = GameState::Won;
            }
        }

        // Positive y zoom: drawing into a render target flips y compared with drawing
        // to the screen, so from_display_rect alone would draw the frame upside down.
        set_camera(&Camera2D {
            zoom: vec2(2.0 / W, 2.0 / H),
            target: vec2(W / 2.0, H / 2.0),
            render_target: Some(target.clone()),
            ..Default::default()
        });
        clear_background(rgb(art::BACKGROUND));
        draw_maze();
        draw_portal(elapsed);

        // HUD bars cover the top and bottom border walls, under the sprites.
        let panel = Color::from_rgba(6, 8, 20, 240);
        let edge = Color::from_rgba(70, 60, 140, 255);
        let key = Color::from_rgba(255, 214, 92, 255);
        let label = Color::from_rgba(236, 240, 255, 255);
        let accent = Color::from_rgba(120, 230, 255, 255);
        draw_rectangle(0.0, 0.0, W, 15.0, panel);
        draw_rectangle(0.0, 15.0, W, 1.0, edge);
        draw_pixel_text("VOID ESCAPE", 5.0, 4.0, 1.0, accent);
        // "MUSIC" is bright only while music is actually audible.
        let music_on = theme.is_some() && music_started && !music_muted;
        let music_label = if music_on { label } else { Color::from_rgba(110, 116, 140, 255) };
        let controls = [("WASD/ARROWS", key), (" MOVE  ", label), ("SPACE", key), (" PUNCH  ", label),
            ("M", key), (" MUSIC", music_label)];
        draw_pixel_runs(&controls, W - 5.0 - runs_width(&controls), 4.0);

        let remaining = enemies.iter().filter(|e| e.active && e.dying <= 0.0).count();
        draw_rectangle(0.0, 163.0, W, 1.0, edge);
        draw_rectangle(0.0, 164.0, W, H - 164.0, panel);
        draw_pixel_text("REACH THE VOID GATE TO ESCAPE", 5.0, 168.0, 1.0, Color::from_rgba(196, 150, 255, 255));
        let count = format!("ROBOTS {remaining}/3");
        draw_pixel_text(&count, W - 5.0 - text_width(&count, 1.0), 168.0, 1.0, label);

        for enemy in enemies.iter().filter(|e| e.active) {
            // Sprites are snapped to whole pixels so they stay crisp and inside their tile.
            let top_left = (enemy.pos - vec2(8.0, 8.0)).round();
            let winding_up = enemy.dying <= 0.0 && enemy.attack_clock % 1.8 > 1.48;
            if enemy.dying > 0.0 {
                // Defeated robots shift colour, fade and sink into the floor of their tile.
                let fade = (enemy.dying / 0.65).clamp(0.0, 1.0);
                let sink = ((1.0 - fade) * 8.0).floor() * 2.0;
                draw_pixel_sprite(&art::ROBOT, top_left.x, top_left.y + sink,
                    Color::new(1.0, 0.35 + fade*0.65, 1.0, fade), top_left.y + TILE);
            } else {
                let tint = if winding_up { Color::from_rgba(255, 130, 130, 255) } else { WHITE };
                draw_pixel_sprite(&art::ROBOT, top_left.x, top_left.y, tint, top_left.y + TILE);
                // Health shows as three lights on the robot's chest.
                for i in 0..3 {
                    draw_rectangle(top_left.x + 4.0 + i as f32*3.0, top_left.y + 10.0, 2.0, 2.0,
                        if i < enemy.hp { LIME } else { Color::from_rgba(30, 36, 52, 255) });
                }
                // Eyes flare orange during the harmless wind-up.
                if winding_up {
                    for ex in [4.0, 10.0] {
                        draw_rectangle(top_left.x + ex, top_left.y + 6.0, 2.0, 2.0, ORANGE);
                    }
                }
            }
        }

        // A small directional fist flash makes the strike readable. It is pulled back
        // if it would land inside a wall.
        if attack_timer > 0.0 {
            let mut reach = 12.0;
            while reach > 4.0 && wall_at(player.x + facing.x*reach, player.y + facing.y*reach) { reach -= 1.0; }
            let fist = (player + facing*reach).round();
            draw_rectangle(fist.x-3.0, fist.y-3.0, 6.0, 6.0, Color::from_rgba(255, 224, 133, 255));
            draw_rectangle(fist.x-1.0, fist.y-1.0, 2.0, 2.0, WHITE);
        }
        let cat_top_left = (player - vec2(8.0, 8.0)).round();
        draw_pixel_sprite(&art::CAT, cat_top_left.x, cat_top_left.y, WHITE, H);

        if state == GameState::Won {
            draw_rectangle(0.0, 0.0, W, H, Color::from_rgba(4, 5, 18, 215));
            let title = "YOU ESCAPED";
            draw_pixel_text(title, ((W - text_width(title, 3.0)) / 2.0).floor(), 58.0, 3.0, Color::from_rgba(120, 236, 255, 255));
            let line = "THE VOID HAS RELEASED YOU";
            draw_pixel_text(line, ((W - text_width(line, 1.0)) / 2.0).floor(), 92.0, 1.0, WHITE);
            let again = [("PRESS ", label), ("ENTER", key), (" TO PLAY AGAIN", label)];
            draw_pixel_runs(&again, ((W - runs_width(&again)) / 2.0).floor(), 112.0);
            if is_key_pressed(KeyCode::Enter) {
                player = start;
                facing = vec2(1.0, 0.0);
                enemies = spawn_enemies();
                state = GameState::Playing;
                elapsed = 0.0;
            }
        }

        set_default_camera();
        clear_background(BLACK);
        draw_texture_ex(&target.texture, 0.0, 0.0, WHITE, DrawTextureParams {
            dest_size: Some(vec2(screen_width(), screen_height())),
            ..Default::default()
        });
        next_frame().await;
    }
}
