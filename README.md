# Terminal Personality

Terminal Personality is a keyboard-first terminal experience for a satirical developer personality test. It turns recurring engineering dilemmas into a playful, reproducible result.

## Objective

The application is designed to feel like a real CLI/TUI tool: it has an intro, menu, a researched question set, progress, back navigation, cancellation, restart, responsive layouts, and scored archetype results.

## Stack

- Rust
- Ratatui
- Crossterm
- TachyonFX

## Run locally

```bash
cargo run
```

The app needs a terminal of at least 54 × 28 cells. Resize it if the compact-space notice appears.

## Command-line options

```bash
terminal-personality --help      # usage and options
terminal-personality --version   # print the version
terminal-personality --lang es   # start in Spanish
```

Without options the app starts in English. See `--help` for the full list.

## Install

With Rust and Cargo installed, install the latest version from `git.alpyr.net` with:

```bash
curl -fsSL https://git.alpyr.net/Angel-JASG/terminal-personality/raw/branch/main/install.sh | sh
```

Then launch it with:

```bash
terminal-personality
```

The installer invokes `cargo install` against the public repository, so it builds the reviewed source locally instead of downloading an opaque binary. If Rust is not installed yet, install it first from [rustup.rs](https://rustup.rs/).

## Controls

| Key | Action |
| --- | --- |
| `↑` / `↓` | Navigate options |
| `Enter` | Confirm / select |
| `Esc` | Go back |
| `r` | Restart the test from results |
| `s` | Save the result to `terminal-personality-result.md` |
| `l` | Switch between English and Spanish |
| `q` | Quit |

## Current status

The current version includes twelve Spanish/English dilemmas about production incidents, warnings, editor setup, mystery code, abstraction, reviews, AI, documentation, flaky tests, dependency risk, attention, and incident handovers. Five archetypes are scored across craft, momentum, forensics, ritual, and collaboration. The content models, scoring interface, effects layer, input map, UI theme, and navigation state remain separated for further expansion.

The interface ships in English and Spanish. Press `l` at any time to switch language; the future content layer can follow the same localized-data pattern.

Results show a profile across the five dimensions, practical next practices to try, and can be saved to a Markdown report with `s`.

Content sources and editorial principles are documented in [docs/content-research.md](docs/content-research.md).

## License

This project is licensed under the [MIT License](LICENSE).
