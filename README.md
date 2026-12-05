# Void Escape

A small 16-bit-inspired maze action game written in Rust with Macroquad. Macroquad renders through WebGL in the browser, so the browser can use the device's graphics hardware. All character and robot sprites are drawn from tiny pixel-art patterns in Rust; no external artwork is required.

## Controls

- **WASD** or arrow keys: move
- **Space**: punch in the direction you're facing
- **Enter**: restart after escaping
- **M**: start the music, then mute or unmute it (the MUSIC label is bright while music is playing)

Robots follow the corridors towards the player and visibly wind up attacks (their eyes flare orange), but their attacks are deliberately harmless. Each robot takes three punches; the lights on its chest show how many it has left. Defeated robots shift colour, sink into the floor and fade away. There are never more than three robots.

The cat and robots are exactly one tile in size and never overlap the walls or each other: robots are solid, so a robot in a corridor blocks your way until you punch it out, and a robot never steps onto a tile the cat is on. Turning into a side corridor is forgiving: if you press a direction slightly before or after a junction, the cat is eased onto the corridor's centre line.

The exit is a swirling void gate, marked `P` in the map. Walk into it to escape; you don't have to defeat the robots first.

## Music

The soundtrack, "Void Escape Theme", is an original chiptune loop written for this game: a pulse-wave lead with a SNES-style echo, a pulse arpeggio, a 4-bit triangle bass and synthesised drums, in A minor at 132 BPM. `src/music.rs` holds the score and a small synthesiser that renders it when the game starts, so the game ships no audio files. Browsers only allow sound after the player interacts with the page, so the music starts on the first key press, whichever key it is, including M.

To preview the theme as a WAV file without running the game:

```sh
cargo run --release --example export_music
```

Desktop builds on Linux need the ALSA development package (`libasound2-dev` on Debian/Ubuntu); browser builds don't.

## Run locally

Install Rust and the WebAssembly target:

```sh
rustup target add wasm32-unknown-unknown
cargo install basic-http-server
```

Build:

```sh
cargo build --release --target wasm32-unknown-unknown
```

Copy the WebAssembly output next to `index.html`:

```sh
cp target/wasm32-unknown-unknown/release/void-escape.wasm ./void_escape.wasm
```

Serve the directory over HTTP (browsers do not load WebAssembly reliably from `file://`):

```sh
basic-http-server .
```

Then open the local address printed by the server.

## Notes

The game uses a 320×180 internal render target, scaled up with nearest-neighbour filtering for crisp pixel edges. The maze, sprites, portal, HUD and effects are all drawn at that low resolution.

## Deploy with Docker and Traefik

The `Dockerfile` builds the game to WebAssembly and serves it from an unprivileged nginx on port 8080. `docker-compose.yml` runs it on the external `traefik_proxy` network with no published host ports, and `deploy/traefik/voidescape.yml` routes `https://voidescape.jaytelford.me` to it through the `websecure` entry point.

1. Copy `deploy/traefik/voidescape.yml` into the directory your Traefik file provider watches.
2. On the server, from this folder:

   ```sh
   docker compose up -d --build
   ```

To deploy a new version, run the same command again.

## License

Copyright (C) 2026 Jay Telford.

Void Escape is split into two parts:

- **Code: GNU AGPL v3 only.** The game's code, including rendering, collision, robot behaviour, the music synthesiser, and the build and deployment files, is licensed under the GNU Affero General Public License, version 3 only (`AGPL-3.0-only`). See `LICENSE`. Anyone may use, study, change and share it. If they distribute it, or let people play a modified version over a network, they must make their source code available under the same licence.
- **Artwork and music: all rights reserved.** The sprites, colour palettes and pixel font (`src/art.rs`) and the music, "Void Escape Theme" (`src/score.rs`), are not covered by the AGPL. That also covers how they look in the game and any recording of the music. No licence is granted. See `LICENSE-ASSETS.md`.

To reuse the code, replace `src/art.rs` and `src/score.rs` with your own artwork and music.

Third-party components keep their own licences: Macroquad, miniquad and their JavaScript loader (`mq_js_bundle.js`) are MIT/Apache-2.0.
