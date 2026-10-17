# Optional DOCX transport

`tmpltr docx` invokes a separately installed headless `wordcraft-cli convert`
(`wordcraft-cli geometry` for `geometry`: printed page sizes and the page
rectangles of content controls, paragraphs and tracked changes, from the layout the
PDF uses; pass the same `--markup` to both).
Normal tmpltr/Typst workflows neither discover nor depend on Wordcraft; there is
no Wordcraft build dependency, GUI launch, or automatic installation.

```bash
tmpltr docx import input.docx -o document.json
tmpltr docx export document.json -o output.docx
tmpltr docx render input.docx -o output.pdf
tmpltr docx geometry input.docx -o geometry.json
# Tracked changes as a redline (and the geometry of that layout)
tmpltr docx render blackline.docx -o redline.pdf --markup
tmpltr docx geometry blackline.docx -o redline.json --markup

# Executable override works before or after the operation:
tmpltr docx --wordcraft-bin /path/to/wordcraft-cli import input.docx -o document.json
tmpltr docx export document.json -o output.docx --wordcraft-bin /path/to/wordcraft-cli
```

## Document contract and limits

The JSON file is **the native Wordcraft document model**, not a tmpltr status
envelope, tmpltr TOML content, or an arbitrary Typst conversion. There is **no
claim of lossless generic conversion** between Typst/TOML, JSON and DOCX, or even
exact preservation of every DOCX feature. Rendering uses Wordcraft's layout,
not tmpltr's Typst templates. Fonts, unsupported DOCX features and backend
versions may affect fidelity.

Wordcraft owns the model and semantic validation. tmpltr rejects malformed JSON
and non-object JSON before export, but does not embed a version-specific
Wordcraft schema. Valid JSON with incompatible document fields can still fail
in the backend. Imported JSON is also checked before publication.

Media and source-format passthrough retention depend on the backend's native
JSON serializer. Backends that skip these fields can lose images or unsupported
parts during JSON roundtrips; use a backend with serialization support when
those features matter. tmpltr adds no envelope or reconstruction layer.

A minimal synthetic native document supported by the tested backend is:

```json
{"body":[{"kind":"para","text":"Synthetic transport test","runs":[{"len":24,"props":{}}]}]}
```

## Backend discovery and configuration

The first selected executable wins, in this order:

1. `--wordcraft-bin PATH` (on `docx` or its operation)
2. `WORDCRAFT_BIN`
3. `[wordcraft].binary` in the existing tmpltr configuration
4. `wordcraft-cli` on `PATH`

A missing/non-executable selected override fails rather than silently falling
back. Paths support `~` and environment expansion; executable names use PATH.
Arguments are passed directly without a shell. The selected backend is trusted
local code, not sandboxed by tmpltr.

Configuration uses tmpltr's existing XDG rules and `--config PATH` override;
see `examples/config.toml` and `examples/config.schema.json`.

```toml
[wordcraft]
binary = "~/.cargo/bin/wordcraft-cli"
```

## Safety and runtime

- Input/output extensions must match the operation (case-insensitive).
- Input must exist. Output's parent directory must already exist.
- Identical or symlink-equivalent input/output paths are rejected.
- Existing output requires `--force`. Output directories and symlinks are denied.
- The backend writes into a private staging directory on the destination
  filesystem. Only a successful, nonempty regular output is atomically
  published. Failures leave the existing destination unchanged and clean staging.
- Without `--force`, publication also rejects output created during conversion.
  With `--force`, atomic replacement is used; no pre-emptive destination deletion.
- `--timeout-secs N` bounds backend runtime; default 60, allowed 1–3600. Timeout
  terminates and reaps the direct backend process. Descendant processes are not
  supervised; `wordcraft-cli convert` is expected to perform work itself.
- `--dry-run` validates files/JSON/extensions and discovers the executable, but
  does not invoke it, stage files, create default config/directories, or write
  output. This cannot prove backend model compatibility or render fidelity.
- `-q` suppresses human success output; `--json` still emits machine-readable
  results. Backend stdout is suppressed and failure stderr is captured, with
  at most 8192 bytes included in diagnostics.

## Machine-readable status

`--json` controls CLI status **on stdout**, separate from the document file.
Success exits 0 and reports:

```json
{"status":"ok","operation":"export","input":"document.json","output":"output.docx","backend":"/path/to/wordcraft-cli","dry_run":false,"diagnostics":[{"code":"FEATURE_FIDELITY_UNVERIFIED","detail":"Native Wordcraft conversion may normalize or omit unsupported DOCX features; this is not a lossless Typst/TOML conversion or a Word-fidelity certification."}]}
```

`operation` is `import`, `export` or `render`. Input/output status paths preserve
CLI spelling; `backend` is the resolved canonical executable path. The explicit
`FEATURE_FIDELITY_UNVERIFIED` diagnostic accompanies every successful conversion;
it is a scope warning, not a per-feature loss inventory.

Failures, including CLI argument errors and nonzero backend exits, emit one
JSON object and exit nonzero:

```json
{"status":"error","error":{"kind":"backend_failed","message":"Wordcraft transport: backend exited with exit status: 17: diagnostic","exit_code":1,"backend_exit_code":17}}
```

`backend_exit_code` is null unless a backend failure has a numeric exit status.
DOCX-specific kinds are `cli_error`, `same_path`, `input_error`, `output_error`,
`invalid_extension`, `output_exists`, `invalid_json`, `backend_not_found`,
`backend_start_error`, `backend_failed`, `backend_timeout`,
`backend_output_error` and `publish_error`. Configuration/IO errors use the
existing tmpltr error kinds (e.g. `config_error`, `toml_parse_error`, `io_error`).
Diagnostic messages are descriptive, not a stable parsing interface.

## Verification

The CLI tests use a deterministic fake backend for conversion, discovery,
denials, dry-run, failure preservation, timeout and publication races.
Ordinary tests require no Wordcraft installation.

```bash
cargo test -p tmpltr --test docx_cli

# Optional live synthetic JSON -> DOCX -> JSON test:
TMPLTR_TEST_WORDCRAFT_BIN=/path/to/wordcraft-cli \
TMPLTR_TEST_WORDCRAFT_HOME=/path/to/isolated/home \
cargo test -p tmpltr --test docx_cli real_synthetic_wordcraft_roundtrip_when_requested
```

The live test checks container output and semantic paragraph text; it does not
assert lossless whole-document equivalence. `TMPLTR_TEST_WORDCRAFT_HOME` is
optional when a custom backend HOME is not needed.
