# Dev container image for Void Escape: Rust plus everything the project needs is
# installed here at build time, so no setup commands run after the container starts.
FROM mcr.microsoft.com/devcontainers/rust:1

# ALSA headers, only needed for desktop (native Linux) builds of the game.
RUN apt-get update \
 && apt-get install -y --no-install-recommends libasound2-dev \
 && rm -rf /var/lib/apt/lists/*

# WebAssembly target and the small web server used by run.sh. Afterwards, drop the
# download cache and make the toolchain writable by the container's normal user.
RUN rustup target add wasm32-unknown-unknown \
 && cargo install basic-http-server \
 && rm -rf /usr/local/cargo/registry \
 && chmod -R a+rwX /usr/local/cargo /usr/local/rustup
