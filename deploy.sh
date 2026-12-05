#!/usr/bin/env bash
# Deploys Void Escape from its zip:
#   - unzips the game into /opt/docker/void-escape
#   - copies its Traefik dynamic config into /opt/docker/traefik/dynamic
#   - builds and starts the container with the project's docker-compose.yml
#
# Usage:  sudo ./deploy.sh [path/to/void-escape-fixed.zip]
# Run it again with a newer zip to deploy an update.
set -euo pipefail

ZIP="${1:-void-escape-fixed.zip}"
APP_DIR="${APP_DIR:-/opt/docker/void-escape}"
TRAEFIK_DYNAMIC_DIR="${TRAEFIK_DYNAMIC_DIR:-/opt/docker/traefik/dynamic}"
NETWORK="traefik_proxy"
CONTAINER="void-escape"
URL="https://voidescape.jaytelford.me"

say()  { printf '\n==> %s\n' "$*"; }
fail() { printf '\nError: %s\n' "$*" >&2; exit 1; }

say "Checking prerequisites"
[ -f "$ZIP" ] || fail "zip not found: $ZIP (pass its path as the first argument)"
command -v unzip >/dev/null || fail "unzip is not installed (on Debian/Ubuntu: sudo apt install unzip)"
command -v docker >/dev/null || fail "docker is not installed"
docker compose version >/dev/null 2>&1 || fail "the docker compose plugin is not available"
docker info >/dev/null 2>&1 || fail "cannot talk to Docker; run this with sudo, or as a user in the docker group"
docker network inspect "$NETWORK" >/dev/null 2>&1 || fail "Docker network '$NETWORK' does not exist"
[ -d "$TRAEFIK_DYNAMIC_DIR" ] || fail "Traefik dynamic config directory not found: $TRAEFIK_DYNAMIC_DIR"
[ -w "$TRAEFIK_DYNAMIC_DIR" ] || fail "no write access to $TRAEFIK_DYNAMIC_DIR; run with sudo"
mkdir -p "$APP_DIR" 2>/dev/null && [ -w "$APP_DIR" ] || fail "no write access to $APP_DIR; run with sudo"

say "Unpacking $ZIP"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
unzip -q "$ZIP" -d "$TMP"
SRC="$TMP/void-escape"
for f in docker-compose.yml Dockerfile deploy/nginx.conf deploy/traefik/voidescape.yml; do
  [ -f "$SRC/$f" ] || fail "$ZIP does not look like the Void Escape deploy zip (missing $f)"
done

say "Installing game files into $APP_DIR"
cp -a "$SRC/." "$APP_DIR/"

say "Installing Traefik config into $TRAEFIK_DYNAMIC_DIR"
install -m 0644 "$APP_DIR/deploy/traefik/voidescape.yml" "$TRAEFIK_DYNAMIC_DIR/voidescape.yml"

say "Building and starting the container (the first build takes a few minutes)"
docker compose --project-directory "$APP_DIR" -f "$APP_DIR/docker-compose.yml" up -d --build --remove-orphans

say "Checking the container"
docker inspect -f '{{json .NetworkSettings.Networks}}' "$CONTAINER" | grep -q "\"$NETWORK\"" \
  || fail "$CONTAINER is not attached to $NETWORK"
for _ in $(seq 1 15); do
  if docker exec "$CONTAINER" wget -q -O /dev/null "http://127.0.0.1:8080/void_escape.wasm" 2>/dev/null; then
    docker compose --project-directory "$APP_DIR" -f "$APP_DIR/docker-compose.yml" ps
    say "Void Escape is live at $URL"
    exit 0
  fi
  sleep 2
done
fail "the container started but is not serving the game; see: docker compose -f $APP_DIR/docker-compose.yml logs"
