# Native document probe

A standalone desktop feasibility test, separate from the CLI build. From the repository root:

```sh
cargo run --locked --manifest-path native-probe/Cargo.toml
```

Requires a local Typst executable (tested with 0.15.1). Two synthetic local TOMLs open as first-page thumbnails; select one, click an outlined field, edit and Apply to update the draft and its preview. Save TOML copy writes a sibling `<stem>.edited.toml`; Export PDF writes `<stem>.pdf`. Neither replaces an existing file. To reopen a copy, set `TMPLTR_PROBE_FILES` to its path before launching. Multiple file paths use the OS path separator.

Only use trusted, single-page TOML/template pairs with inline string slots. The probe invokes the existing local compiler synchronously; it does not sandbox templates, persist recents, autosave, support blocks or provide a system file picker. An invalid document currently prevents startup. No Oqto or network renderer is used. Physical-device touch, mobile fonts/IME and embedded offline compilation are not verified.

**Proof:** `cargo test --locked --manifest-path native-probe/Cargo.toml` also needs Poppler's `pdftotext`. The Rune runtime test clicks a thumbnail and measured slot, commits text, re-renders, saves, reopens and exports. It checks slot geometry changed, a TOML comment survived, existing files were not overwritten, and PDF page dimensions and edited text match the preview. It does not assert pixel identity. Pass `-- --snap gallery.png` to the launch command for a native renderer capture.
