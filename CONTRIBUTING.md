# Contributing

Thanks for helping improve Terminal Personality. Please keep changes small,
reviewed and verifiable locally: this project has no CI.

## Run and verify

```bash
cargo run                                  # interactive TUI, needs >= 54x28 cells
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

All tests live inline as `#[cfg(test)]` modules. Commit only after the three
verification commands pass. Do not update dependency versions as part of an
unrelated change; `Cargo.lock` is committed because the installer uses `--locked`.

## Add a question, step by step

1. Check `docs/content-research.md`: the new prompt must add a fresh pressure
   point, not repeat a tool-war gag, and no answer may be "wrong".
2. Edit `src/content/questions.rs` and add `q("id", localized(language, "English", "Español"), vec![...])`.
   Each answer is `a("answer-id", localized(language, "...", "..."), &[("dimension", weight)])`.
3. Keep the question id and every answer id **identical in both languages**: the
   language toggle rebuilds the catalog and the CLI uses those ids in `--answers`.
4. Give each answer a different mix of the five dimensions: `craft`, `momentum`,
   `forensics`, `ritual`, `collaboration`. Avoid answers that only raise one
   "obviously right" dimension for every option.
5. Update the dilemma count in `src/content/text.rs` (`about_copy`, both
   languages) and in the `Current status` section of `README.md`.
6. Add or adjust tests: both languages must expose the same ids, the same number
   of questions and the same number of answers, and every dimension must be able
   to reach 100.
7. Run the three verification commands and check the catalog with:
   `cargo run -- --list-questions --json | jq length`.

`Localized<T>` in `src/content/localized.rs` owns language selection; UI labels
live in `src/content/text.rs` as a typed catalog. Do not reintroduce string-key
lookups or `copy(english, spanish)` closures in new content.

## Editorial rules

- No answer is objectively wrong; all award a different mix of dimensions.
- Archetypes are original editorial names, not claims about competence.
- No quoting posts or identifying individual users.
- New questions add a pressure point rather than repeating an old gag.
- Every user-facing string exists in English and Spanish.

## Commits and scope

Write commit subjects in Spanish with a prefix: `feat:`, `fix:`, `docs:`,
`refactor:`, `chore:`. Add a short body explaining why. One unit of work per
commit. Do not reformat files unrelated to the change or rename things en masse.

## What we do not accept

- Tool wars (tabs vs spaces, editor flame wars, language tribalism).
- Answers presented as incorrect or as a punchline at the user's expense.
- New UI strings without both translations.
- Silent translation fallbacks: adding a language must be a compile error.
- Generated CI/CD workflows or automatic publish gates; verification is local.

## Releasing

Releases are human-gated. No `git push`, tags, crates.io tokens or AUR uploads
are performed by contributors or agents. See `RELEASE_NOTES.md` and
`docs/release-tracker.md` for the manual steps.
