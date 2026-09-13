#!/bin/sh
set -eu

REPOSITORY="https://git.alpyr.net/Angel-JASG/terminal-personality.git"
PACKAGE="terminal-personality"

if ! command -v cargo >/dev/null 2>&1; then
    printf '%s\n' "Rust and Cargo are required. Install them at https://rustup.rs/ and run this command again." >&2
    exit 1
fi

printf '%s\n' "Installing ${PACKAGE} from git.alpyr.net..."
cargo install --git "$REPOSITORY" --branch main --locked "$PACKAGE"
printf '%s\n' "Installed. Run: ${PACKAGE}"
