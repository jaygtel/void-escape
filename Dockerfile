# syntax=docker/dockerfile:1

# --- Build the game to WebAssembly ---------------------------------------------
FROM rust:1-slim AS build
RUN rustup target add wasm32-unknown-unknown
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY .cargo ./.cargo
COPY src ./src
RUN cargo build --release --locked --target wasm32-unknown-unknown

# --- Serve it with an unprivileged nginx on port 8080 ----------------------------
FROM nginxinc/nginx-unprivileged:alpine
COPY deploy/nginx.conf /etc/nginx/conf.d/default.conf
# Macroquad's JavaScript loader is hosted alongside the game rather than loaded from GitHub.
ADD --chmod=644 https://not-fl3.github.io/miniquad-samples/mq_js_bundle.js /usr/share/nginx/html/mq_js_bundle.js
COPY --from=build /src/target/wasm32-unknown-unknown/release/void-escape.wasm /usr/share/nginx/html/void_escape.wasm
COPY index.html /usr/share/nginx/html/index.html
EXPOSE 8080
