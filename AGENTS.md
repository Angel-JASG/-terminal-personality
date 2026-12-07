# AGENTS.md

Single-crate Rust TUI (Ratatui + Crossterm + TachyonFX). Product intent and principles live in `PRODUCT.md`; editorial rules for content in `docs/content-research.md` — read both before changing copy or screens.

## Commands

```bash
cargo run          # launch the TUI (needs a terminal >= 54x28 cells)
cargo test         # all tests; they live inline as #[cfg(test)] modules
cargo clippy       # keep clean
```

- Rust edition 2024: requires a recent toolchain (1.85+); uses let-chains (`if let ... && let`).
- `Cargo.lock` is committed because `install.sh` installs via `cargo install --git ... --branch main --locked`. Keep it in sync.
- Formatter is default `rustfmt` (no config).

## Architecture

- `src/main.rs` — terminal session setup and dispatch between the TUI and `src/cli.rs` headless mode.
- `src/app.rs` — `App` state machine and `Screen` enum; the only module that knows navigation. All action dispatch happens here.
- `src/content/` — pure data. `questions.rs` (`questions`), `profiles.rs`, `text.rs` (typed UI catalog), `localized.rs` (`Localized<T>`) and `scoring.rs`. Never render here; content is data, not render code.
- `src/cli.rs` — argument parsing and headless output; it reuses the same catalog and `Scorer`, never opens a terminal.
- `src/quiz/` — pure logic (state, scoring, Markdown export). No UI imports.
- `src/ui/` — rendering: `screens/` per-screen functions, `theme.rs` color system, `components/`.
- `src/input/` — `Action` enum + `Input::from_key` key mapping.
- `src/effects/` — `Effects` owns tachyonfx animations; `begin()` adds a short fade, `tick()` is a no-op. Motion stays brief and non-blocking.

## Gotchas an agent will likely hit

- **Everything is bilingual.** UI labels come from the typed `Text` catalog in `src/content/text.rs`; content pairs use `Localized<T>` (`en`/`es`) in `src/content/`. No string-key lookups, no `copy()` closures and no silent translation fallback: adding a language must be a compile error.
- **Question IDs must be identical across languages** — the language toggle rebuilds `questions` from content, and content tests assert both languages expose the same ids, answers count and answer ids.
- **Scoring is config-driven.** `quiz/scoring.rs` evaluates; the model lives in `src/content/scoring.rs`: the dimension catalog (craft, momentum, forensics, ritual, collaboration), the ordered archetype ladder (forensics ≥ 8 → log-detective, ritual ≥ 8 → terminal-purist, craft ≥ 9 → rust-architect, momentum ≥ 9 → pragmatic-shipper, else stack-shaman), `SCORE_MAX` and the per-dimension/per-level insights. Percentage values are normalized by `max_for(questions, dimension)` — the maximum reachable from the real catalog — so no answers report 0. `ARCHETYPE_RULES` still compares raw sums: archetypes do not change when weights are rebalanced. Adding a dimension or archetype means editing this file and its `INSIGHTS` table (5 dimensions × 3 levels, bilingual).
- **Use `Answer::scored(id, text, &[("dimension", weight)])`** for answers; the scoring interface takes the `values` map.
- Keys: `↑/↓` **and** `j/k` navigate, `Enter` confirm, `Esc` back, `q` quit, `r` restart from results, `s` save result to `terminal-personality-result.md` in the cwd (shows a transient notice), `l` toggle language.
- Terminal < 54×28 shows a "too small" notice (`ui/screens/mod.rs`); layout code assumes the minimum.
- Content editorial rules (from `docs/content-research.md`): no answer is "wrong", no tool-war repeats, new questions must add a fresh pressure point.