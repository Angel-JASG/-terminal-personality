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

The app needs a terminal of at least 54 × 18 cells. Resize it if the compact-space notice appears.

## Controls

| Key | Action |
| --- | --- |
| `↑` / `↓` | Navigate options |
| `Enter` | Confirm / select |
| `Esc` | Go back |
| `r` | Restart the test from results |
| `l` | Switch between English and Spanish |
| `q` | Quit |

## Current status

The current version includes eight Spanish/English dilemmas about production incidents, warnings, editor setup, mystery code, abstraction, reviews, AI, and documentation. Five archetypes are scored across craft, momentum, forensics, ritual, and collaboration. The content models, scoring interface, effects layer, input map, UI theme, and navigation state remain separated for further expansion.

The interface ships in English and Spanish. Press `l` at any time to switch language; the future content layer can follow the same localized-data pattern.

Content sources and editorial principles are documented in [docs/content-research.md](docs/content-research.md).

## License

This project is licensed under the [MIT License](LICENSE).
