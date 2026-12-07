# Changelog

All notable changes to this project are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). This project does not
follow Semantic Versioning yet.

## [Unreleased]

The 0.2.0 release candidate is ready; publication and tagging are pending.

## [0.2.0] - 2026-12-06

### Added

- Headless CLI: `--list-questions --json`, `--answers <question=answer,...> --json`
  and `--answers ... --save <path>`; unknown ids exit 2 without a panic.
- System locale detection: `--lang` overrides `LC_ALL`, `LC_MESSAGES` and `LANG`;
  `es*` locales start in Spanish.
- Four new bilingual dilemmas: flaky tests, dependency risk, attention and
  one-line incident handovers. The catalog now has 12 questions × 4 answers.
- A deterministic share code `TP-<ARCH>-<dominant>` shown in the TUI, the Markdown
  report and `--json`.
- `CONTRIBUTING.md` and editorial rules for new content.

### Changed

- Typed UI text catalog: every label is a field, with no string keys and no
  `[MISSING TRANSLATION]` fallback. Adding a language is now a compile error.
- `Localized<T>` is the single language-selection mechanism for questions,
  profiles, dimension labels and insights; `placeholder_questions` is now
  `questions`.
- Dimension scores are normalized by the maximum reachable from the real
  question catalog. Zero answers now show 0 instead of 8. Archetype rules still
  compare raw sums, so the chosen archetype is unchanged.
- Installer accepts `TERMINAL_PERSONALITY_REPO` and checks that Cargo is 1.85+.

### Fixed

- Export tests no longer race over the same filename.
- The atomic writer rejects symlinked and pre-existing temp files instead of
  truncating or following them.
- Headless output reports broken pipes as errors instead of panicking.
- Command-line errors escape control characters before writing to stderr.
