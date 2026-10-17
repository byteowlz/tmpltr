//! CLI-level tests use no Wordcraft installation unless explicitly opted in.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use clap::Parser;
use serde_json::{json, Value};
use tempfile::TempDir;
use tmpltr::cli::{Cli, Command as CliCommand, DocxCommand};

const DOCUMENT: &str = r#"{"body":[{"kind":"para","text":"Synthetic transport test","runs":[{"len":24,"props":{}}]}]}"#;

struct Fixture {
    dir: TempDir,
    input: PathBuf,
    output: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("input.json");
        let output = dir.path().join("output.docx");
        fs::write(&input, DOCUMENT).unwrap();
        Self { dir, input, output }
    }

    fn cli(&self) -> Command {
        let mut cmd = Command::new(assert_cmd::cargo::cargo_bin!("tmpltr"));
        cmd.env("HOME", self.dir.path())
            .env("XDG_CONFIG_HOME", self.dir.path().join("config"))
            .env("XDG_DATA_HOME", self.dir.path().join("data"))
            .env("XDG_CACHE_HOME", self.dir.path().join("cache"))
            .env_remove("WORDCRAFT_BIN")
            .arg("--json");
        cmd
    }

    fn export(&self) -> Command {
        let mut cmd = self.cli();
        cmd.arg("docx")
            .arg("export")
            .arg(&self.input)
            .arg("-o")
            .arg(&self.output);
        cmd
    }
}

fn result(output: &Output) -> Value {
    assert!(
        output.stderr.is_empty(),
        "unexpected stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("one JSON envelope on stdout")
}

fn error(output: &Output, kind: &str, message: &str, backend_exit_code: Option<i32>) {
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        result(output),
        json!({
            "status": "error",
            "error": {
                "kind": kind,
                "message": format!("Wordcraft transport: {message}"),
                "exit_code": 1,
                "backend_exit_code": backend_exit_code
            }
        })
    );
}

fn success(
    output: &Output,
    operation: &str,
    input: &Path,
    destination: &Path,
    backend: &Path,
    dry_run: bool,
) {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    assert_eq!(
        result(output),
        json!({
            "status": "ok", "operation": operation,
            "input": input, "output": destination, "backend": backend, "dry_run": dry_run,
            "diagnostics": [{
                "code": "FEATURE_FIDELITY_UNVERIFIED",
                "detail": "Native Wordcraft conversion may normalize or omit unsupported DOCX features; this is not a lossless Typst/TOML conversion or a Word-fidelity certification."
            }]
        })
    );
}

#[test]
fn parses_transport_commands_and_global_flags() {
    for operation in ["import", "export", "render", "geometry"] {
        let cli = Cli::try_parse_from([
            "tmpltr",
            "docx",
            operation,
            "input.docx",
            "-o",
            "output.json",
            "--wordcraft-bin",
            "custom-backend",
            "--force",
            "--timeout-secs",
            "7",
            "--dry-run",
            "--json",
        ])
        .unwrap();
        assert!(cli.common.json && cli.common.dry_run);
        let CliCommand::Docx {
            command,
            wordcraft_bin,
        } = cli.command
        else {
            panic!("not docx")
        };
        let args = match command {
            DocxCommand::Import(args)
            | DocxCommand::Export(args)
            | DocxCommand::Render(args)
            | DocxCommand::Geometry(args) => args,
        };
        assert_eq!(
            (
                args.input,
                args.output,
                wordcraft_bin,
                args.force,
                args.timeout_secs
            ),
            (
                PathBuf::from("input.docx"),
                PathBuf::from("output.json"),
                Some(PathBuf::from("custom-backend")),
                true,
                7
            )
        );
    }
    assert!(Cli::try_parse_from([
        "tmpltr",
        "docx",
        "--wordcraft-bin",
        "backend",
        "import",
        "in.docx",
        "-o",
        "out.json"
    ])
    .is_ok());
    for seconds in ["0", "3601", "invalid"] {
        assert!(Cli::try_parse_from([
            "tmpltr",
            "docx",
            "export",
            "in.json",
            "-o",
            "out.docx",
            "--timeout-secs",
            seconds
        ])
        .is_err());
    }
    assert!(Cli::try_parse_from(["tmpltr", "docx", "import", "in.docx"]).is_err());
}

#[test]
fn denied_paths_and_invalid_json_never_run_backend() {
    let f = Fixture::new();
    fs::write(&f.output, b"keep destination").unwrap();
    let denied = f.export().output().unwrap();
    error(
        &denied,
        "output_exists",
        "output already exists; use --force",
        None,
    );
    assert_eq!(fs::read(&f.output).unwrap(), b"keep destination");
    assert!(!f.dir.path().join("config").exists());

    let same = f
        .cli()
        .args(["docx", "export"])
        .arg(&f.input)
        .arg("-o")
        .arg(&f.input)
        .arg("--force")
        .output()
        .unwrap();
    error(
        &same,
        "same_path",
        "input and output must be different",
        None,
    );
    assert_eq!(fs::read_to_string(&f.input).unwrap(), DOCUMENT);

    let wrong = f.dir.path().join("wrong.pdf");
    let denied = f
        .cli()
        .args(["docx", "export"])
        .arg(&f.input)
        .arg("-o")
        .arg(&wrong)
        .output()
        .unwrap();
    error(
        &denied,
        "invalid_extension",
        &format!("{} must have a .docx extension", wrong.display()),
        None,
    );
    assert!(!wrong.exists());

    fs::write(&f.input, "[]").unwrap();
    let invalid = f.export().arg("--force").output().unwrap();
    error(
        &invalid,
        "invalid_json",
        "native Wordcraft document JSON must be an object",
        None,
    );
    fs::write(&f.input, "{").unwrap();
    let invalid = f.export().arg("--force").output().unwrap();
    let expected_message = format!(
        "{}: EOF while parsing an object at line 1 column 1",
        f.input.display()
    );
    error(&invalid, "invalid_json", &expected_message, None);
    assert_eq!(fs::read(&f.output).unwrap(), b"keep destination");
}

#[test]
fn missing_backend_and_input_and_parse_errors_are_json() {
    let f = Fixture::new();
    let missing = f
        .export()
        .arg("--wordcraft-bin")
        .arg("tmpltr-definitely-missing-wordcraft")
        .arg("--dry-run")
        .output()
        .unwrap();
    error(&missing, "backend_not_found", "Wordcraft executable tmpltr-definitely-missing-wordcraft not found or not executable; set --wordcraft-bin, WORDCRAFT_BIN or [wordcraft].binary, or install wordcraft-cli on PATH", None);
    assert!(!f.output.exists());
    assert!(!f.dir.path().join("config").exists());

    fs::remove_file(&f.input).unwrap();
    let missing = f.export().output().unwrap();
    assert!(!missing.status.success());
    let message = format!(
        "reading {}: {}",
        f.input.display(),
        fs::canonicalize(&f.input).unwrap_err()
    );
    error(&missing, "input_error", &message, None);

    let invalid = f
        .cli()
        .args(["docx", "export", "in.json"])
        .output()
        .unwrap();
    assert_eq!(invalid.status.code(), Some(1));
    let parsed = result(&invalid);
    let message = parsed["error"]["message"].as_str().unwrap();
    assert!(message.contains("--output <PATH>"));
    assert_eq!(
        parsed,
        json!({"status":"error","error":{"kind":"cli_error","message":message,"exit_code":1,"backend_exit_code":null}})
    );
}

#[test]
fn dry_run_never_creates_config_or_output_or_runs_executable() {
    let f = Fixture::new();
    // tmpltr itself is discoverable/executable, but would fail if invoked as the backend.
    let backend = fs::canonicalize(assert_cmd::cargo::cargo_bin!("tmpltr")).unwrap();
    let dry = f
        .export()
        .arg("--dry-run")
        .arg("--wordcraft-bin")
        .arg(&backend)
        .output()
        .unwrap();
    success(&dry, "export", &f.input, &f.output, &backend, true);
    assert_eq!(fs::read_to_string(&f.input).unwrap(), DOCUMENT);
    assert_eq!(fs::read_dir(f.dir.path()).unwrap().count(), 1);
}

#[cfg(unix)]
mod fake {
    use super::*;
    use std::os::unix::fs::{symlink, PermissionsExt};

    fn backend(f: &Fixture, name: &str) -> PathBuf {
        let path = f.dir.path().join(name);
        fs::write(
            &path,
            r#"#!/usr/bin/env bash
set -eu
if [[ $1 == geometry ]]; then [[ $# == 2 || ($# == 3 && $3 == --markup) ]] || exit 94; printf '%s' "{\"pages\":[{\"page\":1,\"w\":595.3,\"h\":841.9}],\"controls\":[],\"paragraphs\":[],\"markup\":$([[ $# == 3 ]] && echo true || echo false)}"; exit 0; fi
[[ ($# == 3 || ($# == 4 && $4 == --markup)) && $1 == convert ]] || exit 91
[[ ! -e $3 ]] || exit 92
printf 'ran' > "$FAKE_MARKER"
printf 'ignored backend chatter\n'
case ${FAKE_MODE:-ok} in
  fail) printf 'partial' > "$3"; printf 'synthetic rejection' >&2; exit 17 ;;
  timeout) exec sleep 10 ;;
  missing) exit 0 ;;
  empty) : > "$3"; exit 0 ;;
  bad-json) printf '{' > "$3"; exit 0 ;;
  symlink) ln -s "$2" "$3"; exit 0 ;;
  race) printf 'racing writer' > "$FAKE_DESTINATION" ;;
esac
case "$3" in
  *.json) printf '%s' '{"body":[{"kind":"para","text":"Synthetic","runs":[]}]}' > "$3" ;;
  *.docx) printf 'synthetic DOCX' > "$3" ;;
  *.pdf) printf '%%PDF-synthetic' > "$3" ;;
  *) exit 93 ;;
esac
"#,
        )
        .unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    fn export(f: &Fixture, backend: &Path) -> Command {
        let mut cmd = f.export();
        cmd.arg("--wordcraft-bin")
            .arg(backend)
            .env("FAKE_MARKER", f.dir.path().join("marker"))
            .env("FAKE_DESTINATION", &f.output);
        cmd
    }

    #[test]
    fn deterministic_export_import_render_and_force() {
        let f = Fixture::new();
        let backend = backend(&f, "fake backend with spaces");
        let canonical_backend = fs::canonicalize(&backend).unwrap();
        let out = export(&f, &backend).output().unwrap();
        success(
            &out,
            "export",
            &f.input,
            &f.output,
            &canonical_backend,
            false,
        );
        assert_eq!(fs::read(&f.output).unwrap(), b"synthetic DOCX");
        let imported = f.dir.path().join("roundtrip.json");
        let out = f
            .cli()
            .args(["docx", "import"])
            .arg(&f.output)
            .arg("-o")
            .arg(&imported)
            .arg("--wordcraft-bin")
            .arg(&backend)
            .env("FAKE_MARKER", f.dir.path().join("marker"))
            .output()
            .unwrap();
        success(
            &out,
            "import",
            &f.output,
            &imported,
            &canonical_backend,
            false,
        );
        assert_eq!(
            serde_json::from_slice::<Value>(&fs::read(&imported).unwrap()).unwrap(),
            json!({"body":[{"kind":"para","text":"Synthetic","runs":[]}]})
        );
        let pdf = f.dir.path().join("out.pdf");
        let out = f
            .cli()
            .args(["docx", "render"])
            .arg(&f.output)
            .arg("-o")
            .arg(&pdf)
            .arg("--wordcraft-bin")
            .arg(&backend)
            .env("FAKE_MARKER", f.dir.path().join("marker"))
            .output()
            .unwrap();
        success(&out, "render", &f.output, &pdf, &canonical_backend, false);
        assert_eq!(fs::read(pdf).unwrap(), b"%PDF-synthetic");
        let geometry = f.dir.path().join("geometry.json");
        let out = f
            .cli()
            .args(["docx", "geometry"])
            .arg(&f.output)
            .arg("-o")
            .arg(&geometry)
            .arg("--wordcraft-bin")
            .arg(&backend)
            .output()
            .unwrap();
        success(
            &out,
            "geometry",
            &f.output,
            &geometry,
            &canonical_backend,
            false,
        );
        assert_eq!(
            serde_json::from_slice::<Value>(&fs::read(&geometry).unwrap()).unwrap(),
            json!({"pages":[{"page":1,"w":595.3,"h":841.9}],"controls":[],"paragraphs":[],"markup":false})
        );
        // --markup reaches the backend for geometry, and import/export refuse it.
        let out = f
            .cli()
            .args(["docx", "geometry"])
            .arg(&f.output)
            .arg("-o")
            .arg(&geometry)
            .args(["--force", "--markup"])
            .arg("--wordcraft-bin")
            .arg(&backend)
            .output()
            .unwrap();
        success(
            &out,
            "geometry",
            &f.output,
            &geometry,
            &canonical_backend,
            false,
        );
        assert_eq!(
            serde_json::from_slice::<Value>(&fs::read(&geometry).unwrap()).unwrap()["markup"],
            json!(true)
        );
        let out = export(&f, &backend).arg("--markup").output().unwrap();
        assert!(!out.status.success());
        assert_eq!(
            serde_json::from_slice::<Value>(&out.stdout).unwrap()["error"]["kind"],
            json!("invalid_option")
        );
        fs::write(&f.output, "old").unwrap();
        let out = export(&f, &backend).arg("--force").output().unwrap();
        success(
            &out,
            "export",
            &f.input,
            &f.output,
            &canonical_backend,
            false,
        );
        assert_eq!(fs::read(&f.output).unwrap(), b"synthetic DOCX");
        assert!(fs::read_dir(f.dir.path()).unwrap().all(|entry| !entry
            .unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with(".tmpltr-docx-")));
    }

    #[test]
    fn backend_failures_timeout_and_bad_outputs_preserve_destination() {
        let f = Fixture::new();
        let backend = backend(&f, "backend");
        fs::write(&f.output, "original").unwrap();
        let failed = export(&f, &backend)
            .arg("--force")
            .env("FAKE_MODE", "fail")
            .output()
            .unwrap();
        error(
            &failed,
            "backend_failed",
            "backend exited with exit status: 17: synthetic rejection",
            Some(17),
        );
        for mode in ["missing", "empty", "symlink"] {
            let failed = export(&f, &backend)
                .arg("--force")
                .env("FAKE_MODE", mode)
                .output()
                .unwrap();
            assert!(!failed.status.success());
            let message = result(&failed)["error"]["message"]
                .as_str()
                .unwrap()
                .strip_prefix("Wordcraft transport: ")
                .unwrap()
                .to_string();
            error(&failed, "backend_output_error", &message, None);
            assert_eq!(fs::read_to_string(&f.output).unwrap(), "original");
        }
        let failed = export(&f, &backend)
            .arg("--force")
            .arg("--timeout-secs")
            .arg("1")
            .env("FAKE_MODE", "timeout")
            .output()
            .unwrap();
        error(
            &failed,
            "backend_timeout",
            "backend exceeded 1 seconds",
            None,
        );
        assert_eq!(fs::read_to_string(&f.output).unwrap(), "original");
        assert!(fs::read_dir(f.dir.path()).unwrap().all(|entry| !entry
            .unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with(".tmpltr-docx-")));
    }

    #[test]
    fn invalid_import_output_and_concurrent_creation_are_not_published() {
        let f = Fixture::new();
        let backend = backend(&f, "backend");
        fs::write(&f.output, "synthetic DOCX").unwrap();
        let imported = f.dir.path().join("imported.json");
        fs::write(&imported, "original").unwrap();
        let failed = f
            .cli()
            .args(["docx", "import"])
            .arg(&f.output)
            .arg("-o")
            .arg(&imported)
            .arg("--force")
            .arg("--wordcraft-bin")
            .arg(&backend)
            .env("FAKE_MARKER", f.dir.path().join("marker"))
            .env("FAKE_MODE", "bad-json")
            .output()
            .unwrap();
        let message = result(&failed)["error"]["message"]
            .as_str()
            .unwrap()
            .strip_prefix("Wordcraft transport: ")
            .unwrap()
            .to_string();
        error(&failed, "invalid_json", &message, None);
        assert_eq!(fs::read_to_string(&imported).unwrap(), "original");
        fs::remove_file(&f.output).unwrap();
        let failed = export(&f, &backend)
            .env("FAKE_MODE", "race")
            .output()
            .unwrap();
        let message = result(&failed)["error"]["message"]
            .as_str()
            .unwrap()
            .strip_prefix("Wordcraft transport: ")
            .unwrap()
            .to_string();
        error(&failed, "publish_error", &message, None);
        assert_eq!(fs::read_to_string(&f.output).unwrap(), "racing writer");
    }

    #[test]
    fn symlink_aliases_are_denied_and_dry_run_does_not_execute() {
        let f = Fixture::new();
        let backend = backend(&f, "backend");
        symlink(&f.input, &f.output).unwrap();
        let failed = export(&f, &backend).arg("--force").output().unwrap();
        error(
            &failed,
            "same_path",
            "input and output resolve to the same file",
            None,
        );
        fs::remove_file(&f.output).unwrap();
        let dry = export(&f, &backend).arg("--dry-run").output().unwrap();
        success(
            &dry,
            "export",
            &f.input,
            &f.output,
            &fs::canonicalize(&backend).unwrap(),
            true,
        );
        assert!(!f.dir.path().join("marker").exists());
        assert!(!f.dir.path().join("config").exists());
        assert!(!f.output.exists());
    }

    #[test]
    fn backend_discovery_priority_cli_env_config_path_and_no_normal_dependency() {
        let f = Fixture::new();
        let config_backend = backend(&f, "configured");
        let env_backend = backend(&f, "environment");
        let cli_backend = backend(&f, "cli");
        let path_backend = backend(&f, "wordcraft-cli");
        let config = f.dir.path().join("backend.toml");
        fs::write(&config, "[wordcraft]\nbinary = '~/configured'\n").unwrap();
        for (explicit, env, config_arg, expected) in [
            (
                Some(&cli_backend),
                Some(&env_backend),
                Some(&config),
                &cli_backend,
            ),
            (None, Some(&env_backend), Some(&config), &env_backend),
            (None, None, Some(&config), &config_backend),
            (None, None, None, &path_backend),
        ] {
            let mut cmd = f.export();
            cmd.arg("--dry-run").env("PATH", f.dir.path());
            if let Some(path) = explicit {
                cmd.arg("--wordcraft-bin").arg(path);
            }
            if let Some(path) = env {
                cmd.env("WORDCRAFT_BIN", path);
            }
            if let Some(path) = config_arg {
                cmd.arg("--config").arg(path);
            }
            let out = cmd.output().unwrap();
            success(
                &out,
                "export",
                &f.input,
                &f.output,
                &fs::canonicalize(expected).unwrap(),
                true,
            );
        }
        // A selected but missing override must not fall through to another backend.
        let out = f
            .export()
            .arg("--dry-run")
            .arg("--config")
            .arg(&config)
            .env("WORDCRAFT_BIN", "missing-override")
            .output()
            .unwrap();
        error(&out, "backend_not_found", "Wordcraft executable missing-override not found or not executable; set --wordcraft-bin, WORDCRAFT_BIN or [wordcraft].binary, or install wordcraft-cli on PATH", None);
        let normal = f
            .cli()
            .arg("templates")
            .env("WORDCRAFT_BIN", "missing-override")
            .output()
            .unwrap();
        assert!(
            normal.status.success(),
            "{}",
            String::from_utf8_lossy(&normal.stderr)
        );
    }
}

/// Opt in with TMPLTR_TEST_WORDCRAFT_BIN; ordinary cargo test never requires Wordcraft.
#[test]
fn real_synthetic_wordcraft_roundtrip_when_requested() {
    let Some(backend) = std::env::var_os("TMPLTR_TEST_WORDCRAFT_BIN") else {
        return;
    };
    let f = Fixture::new();
    let backend = fs::canonicalize(backend).unwrap();
    let mut export = f.export();
    export.arg("--wordcraft-bin").arg(&backend);
    if let Some(home) = std::env::var_os("TMPLTR_TEST_WORDCRAFT_HOME") {
        export.env("HOME", home);
    }
    let out = export.output().unwrap();
    success(&out, "export", &f.input, &f.output, &backend, false);
    assert!(fs::read(&f.output).unwrap().starts_with(b"PK"));
    let imported = f.dir.path().join("roundtrip.json");
    let mut import = f.cli();
    import
        .args(["docx", "import"])
        .arg(&f.output)
        .arg("-o")
        .arg(&imported)
        .arg("--wordcraft-bin")
        .arg(&backend);
    if let Some(home) = std::env::var_os("TMPLTR_TEST_WORDCRAFT_HOME") {
        import.env("HOME", home);
    }
    let out = import.output().unwrap();
    success(&out, "import", &f.output, &imported, &backend, false);
    let document: Value = serde_json::from_slice(&fs::read(imported).unwrap()).unwrap();
    let paragraphs: Vec<_> = document["body"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|block| block["text"].as_str())
        .collect();
    assert_eq!(paragraphs, vec!["Synthetic transport test"]);
    // Assert semantic text, not lossless whole-document equivalence.
    let pdf = f.dir.path().join("render.pdf");
    let mut render = f.cli();
    render
        .args(["docx", "render"])
        .arg(&f.output)
        .arg("-o")
        .arg(&pdf)
        .arg("--wordcraft-bin")
        .arg(&backend);
    if let Some(home) = std::env::var_os("TMPLTR_TEST_WORDCRAFT_HOME") {
        render.env("HOME", home);
    }
    let out = render.output().unwrap();
    success(&out, "render", &f.output, &pdf, &backend, false);
    assert!(fs::read(pdf).unwrap().starts_with(b"%PDF-"));
}
