# AGENTS.md

tmpltr: Rust CLI that renders TOML content files through Typst templates (PDF/SVG/HTML) by invoking the `typst` binary.

## Layout

- `src/`: CLI (`cli/`), content model, compiler (`typst.rs`), brands, config.
- `typst_templates/tmpltr-lib.typ`: helper lib, embedded via `include_str!`. Rebuild after editing it.
- `templates/`: bundled templates (`.typ` + `.toml`). `examples/`: commented config and schemas.

## Workflow

- After changes: `cargo fmt`, then `cargo test`. `just check-all` (fmt-check, clippy, test) only when asked.
- Clippy idioms: collapse trivial `if`s, inline `format!` args, method references over redundant closures.
- Tests assert on full values, not individual fields.
- Render regressions: compare SVG hashes of `templates/*` before and after. Do not use `--format png`; it currently writes PDF (trx-13ep).
- `editable` / `editable-block` emit `<tmpltr-slot>` metadata (`tmpltr slots`). It must stay invisible: rendering may not change.

## Rules

- Never publish to registries without explicit approval.
- Refactor in place; no `FooV2`, no compatibility shims.
- Same behavior on Windows 11, Linux, macOS 14+.
- No author/timestamp file headers.
- CLI: subcommands for verbs; `-q`, `-v`, `--json`, `--dry-run`; honor NO_COLOR; completions from the clap definitions.
- Config: XDG paths, `~`/env expansion, default config created on first run, commented example in `examples/`.
- Do only what is asked: no unsolicited files or docs. README updates concise, no emojis.
- Never commit secrets or sensitive paths.

## Issues

- Track issues with `trx` (`trx list`, `trx create "..." -t bug -d -`, `trx close <id> -r "..."`).
- Commit `.trx/` together with the related code.
