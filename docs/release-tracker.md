# Release tracker

Rama: `feat/public-release` (desde `c9dbabc`). Estado verificado el 2026-12-06.

## Estado

- **Fase 0 — completada.** Línea base; test flaky de export arreglado en `2f7baa0`.
- **Fase 1 — completada.** `f1bc5ef` (metadatos de crate y gitignore), `e313049` (install con remoto configurable) y `8c54baf` (demo GIF 1200×700 grabado en workspace 4, tape y README).
- **Fase 2 — completada.** `cfa07f6` (catálogo y resultados headless con `serde_json`), `7e69944` (`--save` con writer atómico). CLI headless operativa; 32 tests verdes (`cargo test`).
- **Fase 3 — completada.** `4672761` (catálogo tipado de UI, borra `src/ui/text.rs`), `53aed01` (`Localized<T>` en contenido, `placeholder_questions` → `questions`). fmt/clippy/tests 36/36, greps vacíos.
- **Fase 4 — completada.** `2dd8152` (normalización del scoring por máximo alcanzable). 40 tests verdes (`cargo test`).
- **Fase 5 — completada.** `eda6105` (código compartible `TP-<ARCH>-<dominant>`). 42 tests verdes (`cargo test`).
- **Fase 6 — completada.** `39ea833` (detección de idioma del sistema), `5220c54` (test flaky/CVE), `3345332` (atención/traspaso). Catálogo 12×4; 47 tests verdes (`cargo test`).
- **Fase 7 — completada.** `dde2dda` (CONTRIBUTING, CHANGELOG y README) y `docs: preparar release 0.2.0` (PRODUCT.md, AGENTS.md, RELEASE_NOTES y versión 0.2.0). Decisión humana: actualizar PRODUCT.md y AGENTS.md; bump de versión aprobado. 47 tests verdes.
- **Fase 8 — preparada sin publicar.** `cargo publish --dry-run` pasó (aviso: `pin-project-lite 0.2.17` yanked), `cargo package --list` incluye README/LICENSE/lock y `6313517` añade `packaging/PKGBUILD` (`bash -n` y `makepkg --printsrcinfo` OK).

## Pendientes

- **Fase 8 — publicación**: fusionar a `main`, push, tag `v0.2.0`, crates.io con token propio y AUR con cuenta propia.
- Sustituir `sha256sums=('SKIP')` en `packaging/PKGBUILD` por el hash real del tarball del tag antes de subir a AUR.

## Próximos pasos

1. Fusionar `feat/public-release` en `main` antes de publicar: `install.sh` instala desde `--branch main`.
2. Crear y pushear el tag `v0.2.0`; calcular el sha256 del tarball y fijarlo en el PKGBUILD.
3. Publicar en crates.io y AUR solo con token/cuenta propios y confirmación explícita; no ejecutar push ni tags sin esa confirmación.
