#!/bin/sh
set -eu

REPOSITORY="${TERMINAL_PERSONALITY_REPO:-https://github.com/Angel-JASG/terminal-personality.git}"
PACKAGE="terminal-personality"
MIN_CARGO_MINOR=85

if ! command -v cargo >/dev/null 2>&1; then
    printf '%s\n' "Rust and Cargo are required. Install them at https://rustup.rs/ and run this command again." >&2
    exit 1
fi

# Edition 2024 needs Cargo 1.85 or newer; fail early with an actionable message.
cargo_version="$(cargo --version | sed -n 's/^cargo \([0-9][0-9]*\)\.\([0-9][0-9]*\).*/\1.\2/p')"
case "$cargo_version" in
    *[!0-9.]*|.*|*..*|"")
        printf '%s\n' "Could not read the Cargo version. Edition 2024 requires Cargo 1.85 or newer." >&2
        exit 1
        ;;
esac
cargo_major="${cargo_version%%.*}"
cargo_minor="${cargo_version#*.}"
if [ "$cargo_major" -lt 1 ] || { [ "$cargo_major" -eq 1 ] && [ "$cargo_minor" -lt "$MIN_CARGO_MINOR" ]; }; then
    printf '%s\n' "Cargo ${cargo_version} is too old: edition 2024 requires Cargo 1.85 or newer. Update with rustup update." >&2
    exit 1
fi

printf '%s\n' "Installing ${PACKAGE} from ${REPOSITORY}..."
cargo install --git "$REPOSITORY" --branch main --locked "$PACKAGE"
printf '%s\n' "Installed. Run: ${PACKAGE}"
