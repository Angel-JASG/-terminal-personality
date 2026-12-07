# Release notes — 0.2.0

Status: release candidate on `feat/public-release`. Tagging, push and
publishing are **human steps** and have not been performed.

## What changed since 0.1.0

- The quiz grew from 8 to 12 bilingual dilemmas. New pressure points: flaky
  tests in CI, a critical CVE with a breaking fix, interrupted deep work and a
  one-line incident handover. Every answer is defensible and all five
  dimensions remain reachable at 100.
- The TUI keeps its flow (intro → menu → quiz → results) and gains a
  deterministic share code `TP-<ARCH>-<dominant>` in the results panel. The
  Markdown report and the JSON output show the same code.
- A headless CLI was added: `--list-questions --json`, `--answers ... --json`
  and `--answers ... --save <path>`. It reuses the question catalog and
  `Scorer`, works without a TTY, and exits 2 with a message on stderr for
  unknown ids or arguments. `--help` and `--version` remain.
- Language selection follows `--lang`, then `LC_ALL`, `LC_MESSAGES`, `LANG`,
  then English. `es*` locales select Spanish. Pressing `l` still toggles the
  TUI language.
- Internationalization is now one typed system: `src/content/text.rs` holds UI
  labels as fields, and `Localized<T>` selects `en`/`es` for content. There is
  no `[MISSING TRANSLATION]` fallback and no `copy()` closure.
- Scores are normalized by the maximum reachable from the real question
  catalog, so unanswered dimensions show 0 instead of 8. Archetype rules still
  use raw sums, so the archetype decision is unchanged.
- `install.sh` accepts `TERMINAL_PERSONALITY_REPO` and refuses Cargo older than
  1.85. The writer refuses symlinked or pre-existing temp files.

## Verification performed locally

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test                       # 47 passed, 0 failed
cargo check                      # ok
cargo run -- --version           # terminal-personality 0.2.0
```

Additional checks: JSON via `jq` for both languages, exit 2 for invalid ids and
arguments, TUI entered and exited with `q`, language toggle with `l`, codes
`TP-LOG-100`, `TP-PUR-100` (both asserted by tests), `TP-ARC-90` (observed via
the CLI), and Markdown export content.

## Pending human steps

1. Merge `feat/public-release` into `main`: `install.sh` installs
   `--branch main`, so publishing from the feature branch would ship 0.1.0.
2. Push and create/push the annotated tag `v0.2.0`. `packaging/PKGBUILD`
   currently uses `sha256sums=('SKIP')` because the tag does not exist yet:
   replace it with the real sha256 of the tag tarball before uploading to AUR.
3. Publish to crates.io with your own token (`cargo publish --dry-run` first).
4. Publish `packaging/PKGBUILD` to the AUR with your own account.
5. No CI/CD is configured: verification stays local.
