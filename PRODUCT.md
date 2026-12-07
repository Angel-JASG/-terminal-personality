# Product

<!-- impeccable:product-schema 1 -->

## Platform

adaptive

## Stack

Rust, Ratatui, Crossterm and TachyonFX, explicitly specified for this greenfield project.

## Users

Developers running an interactive terminal experience locally, primarily for a playful self-assessment, and developers scripting the same result without a TTY.

## Product Purpose

Terminal Personality is a satirical personality test for programmers. It turns recurring engineering dilemmas into a reproducible profile and a shareable result. The interactive flow is the primary experience; the headless CLI exists to reproduce the same content and scoring in scripts.

## Positioning

A keyboard-first personality experience designed as a real terminal application rather than a text questionnaire, with a headless mode for automation.

## Operating Context

Users run the binary in resizable terminal emulators (minimum 54 × 28 cells) and navigate with a keyboard, or call the same binary from a pipe with `--json`.

## Capabilities and Constraints

The shipped flow includes intro, menu, a 12-question bilingual quiz, progress, back navigation, cancellation, restart, five scored dimensions, five archetypes, an exportable Markdown report, a deterministic share code and a headless JSON CLI. Content is data, separated from rendering and scoring logic.

## Brand Commitments

Professional, modern, minimal, technical, lightly absurd, and restrained in color. It must not resemble a corporate form, retro ASCII program, or generic TUI demo.

## Evidence on Hand

The question catalog, profiles, dimension catalog, archetype ladder and result copy are final and documented in `src/content/` and `docs/content-research.md`. All user-facing strings exist in English and Spanish. Answers are defensible; no option is presented as objectively wrong.

## Product Principles

- Keyboard flow is obvious and reversible.
- Content is data, not render code.
- A small visual system governs every screen.
- Motion is brief, subtle, and never blocks interaction.
- Language selection has a single typed mechanism; adding a language is a compile error.
- Scores reflect the maximum reachable from the real catalog, but archetype rules use raw thresholds.
