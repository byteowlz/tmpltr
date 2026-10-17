//! Optional headless native-Wordcraft transport; no Typst/TOML translation.

use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use crate::config::{expand_path, load_or_create_config, AppConfig, ResolvedPaths};
use crate::error::{Error, Result};

use super::{CommonOpts, DocxArgs, DocxCommand};

fn failure(kind: &'static str, message: impl Into<String>) -> Error {
    Error::Docx {
        kind,
        message: message.into(),
        backend_exit_code: None,
    }
}

/// DOCX failures always produce one JSON envelope on stdout and a nonzero exit.
pub fn print_error(error: &Error) {
    let backend_exit_code = match error {
        Error::Docx {
            backend_exit_code, ..
        } => *backend_exit_code,
        _ => None,
    };
    println!(
        "{}",
        serde_json::json!({
            "status": "error",
            "error": {
                "kind": error.kind(),
                "message": error.to_string(),
                "exit_code": error.exit_code(),
                "backend_exit_code": backend_exit_code
            }
        })
    );
}

/// Execute the transport without loading unrelated registries or caches.
pub fn handle_docx(
    common: &CommonOpts,
    command: DocxCommand,
    wordcraft_bin: Option<&Path>,
) -> Result<()> {
    let (operation, input_ext, output_ext, args) = match command {
        DocxCommand::Import(args) => ("import", "docx", "json", args),
        DocxCommand::Export(args) => ("export", "json", "docx", args),
        DocxCommand::Render(args) => ("render", "docx", "pdf", args),
        DocxCommand::Geometry(args) => ("geometry", "docx", "json", args),
    };
    if args.markup && !matches!(operation, "render" | "geometry") {
        return Err(failure(
            "invalid_option",
            "--markup applies to render and geometry only",
        ));
    }
    let (input, output) = validate_paths(&args, input_ext, output_ext)?;
    if operation == "export" {
        validate_json(&input)?;
    }

    // A dry run reads an existing config, but never creates defaults or directories.
    let paths = ResolvedPaths::discover(common.config.clone())?;
    let config = if common.dry_run {
        if paths.config_file.exists() {
            toml::from_str(&fs::read_to_string(&paths.config_file)?)?
        } else {
            AppConfig::default()
        }
    } else {
        load_or_create_config(&paths)?
    };
    let backend = discover_backend(wordcraft_bin, &config.wordcraft.binary)?;

    if !common.dry_run {
        convert(&backend, operation, &input, &output, &args, output_ext)?;
    }

    if common.json {
        println!(
            "{}",
            serde_json::json!({
                "status": "ok",
                "operation": operation,
                "input": args.input,
                "output": args.output,
                "backend": backend,
                "dry_run": common.dry_run,
                "diagnostics": [{
                    "code": "FEATURE_FIDELITY_UNVERIFIED",
                    "detail": "Native Wordcraft conversion may normalize or omit unsupported DOCX features; this is not a lossless Typst/TOML conversion or a Word-fidelity certification."
                }]
            })
        );
    } else if !common.quiet {
        let prefix = if common.dry_run {
            "Would write"
        } else {
            "Wrote"
        };
        println!(
            "{prefix} {} via {}",
            args.output.display(),
            backend.display()
        );
        eprintln!(
            "Note: native Wordcraft conversion; unsupported DOCX feature fidelity is unverified."
        );
    }
    Ok(())
}

fn require_extension(path: &Path, expected: &str) -> Result<()> {
    if path
        .extension()
        .and_then(|value| value.to_str())
        .is_some_and(|value| value.eq_ignore_ascii_case(expected))
    {
        Ok(())
    } else {
        Err(failure(
            "invalid_extension",
            format!("{} must have a .{expected} extension", path.display()),
        ))
    }
}

fn validate_paths(
    args: &DocxArgs,
    input_ext: &str,
    output_ext: &str,
) -> Result<(PathBuf, PathBuf)> {
    let input = expand_path(&args.input)?;
    let output = expand_path(&args.output)?;
    if input == output {
        return Err(failure("same_path", "input and output must be different"));
    }
    let resolved_input = fs::canonicalize(&input)
        .map_err(|err| failure("input_error", format!("reading {}: {err}", input.display())))?;
    if fs::canonicalize(&output).is_ok_and(|path| path == resolved_input) {
        return Err(failure(
            "same_path",
            "input and output resolve to the same file",
        ));
    }
    require_extension(&input, input_ext)?;
    require_extension(&output, output_ext)?;
    if !input.is_file() {
        return Err(failure("input_error", "input must be a regular file"));
    }
    match fs::symlink_metadata(&output) {
        Ok(_) if !args.force => {
            return Err(failure(
                "output_exists",
                "output already exists; use --force",
            ));
        }
        Ok(meta) if !meta.is_file() => {
            return Err(failure(
                "output_error",
                "output must not be a directory or symlink",
            ));
        }
        Err(err) if err.kind() != std::io::ErrorKind::NotFound => return Err(err.into()),
        _ => {}
    }
    // Resolve the parent once; stage on the same filesystem for atomic publication.
    let parent = output
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let parent = fs::canonicalize(parent).map_err(|err| {
        failure(
            "output_error",
            format!("output directory must exist: {err}"),
        )
    })?;
    let name = output
        .file_name()
        .ok_or_else(|| failure("output_error", "output needs a filename"))?;
    // Keep the source filename/extension: Wordcraft infers format from it, even
    // when it is a symlink to a file with a different name.
    let input = if input.is_absolute() {
        input
    } else {
        std::env::current_dir()?.join(input)
    };
    Ok((input, parent.join(name)))
}

fn validate_json(path: &Path) -> Result<()> {
    let value: serde_json::Value = serde_json::from_reader(File::open(path)?)
        .map_err(|err| failure("invalid_json", format!("{}: {err}", path.display())))?;
    if !value.is_object() {
        return Err(failure(
            "invalid_json",
            "native Wordcraft document JSON must be an object",
        ));
    }
    // The optional backend, not tmpltr, owns version-specific model validation.
    Ok(())
}

fn discover_backend(cli: Option<&Path>, configured: &str) -> Result<PathBuf> {
    let candidate = cli
        .map(Path::to_path_buf)
        .or_else(|| std::env::var_os("WORDCRAFT_BIN").map(PathBuf::from))
        .or_else(|| (!configured.is_empty()).then(|| PathBuf::from(configured)))
        .unwrap_or_else(|| PathBuf::from("wordcraft-cli"));
    let candidate = expand_path(&candidate)?;
    let backend = which::which(&candidate).map_err(|_| {
        failure(
            "backend_not_found",
            format!("Wordcraft executable {} not found or not executable; set --wordcraft-bin, WORDCRAFT_BIN or [wordcraft].binary, or install wordcraft-cli on PATH", candidate.display()),
        )
    })?;
    Ok(fs::canonicalize(backend)?)
}

fn convert(
    backend: &Path,
    operation: &str,
    input: &Path,
    output: &Path,
    args: &DocxArgs,
    output_ext: &str,
) -> Result<()> {
    let staging = tempfile::Builder::new()
        .prefix(".tmpltr-docx-")
        .tempdir_in(output.parent().unwrap())?;
    let staged = staging.path().join(format!("output.{output_ext}"));
    let mut stderr = tempfile::tempfile_in(staging.path())?;
    let markup: &[&std::ffi::OsStr] = if args.markup {
        &["--markup".as_ref()]
    } else {
        &[]
    };
    if operation == "geometry" {
        // The backend prints geometry to stdout; it is staged like any other output.
        let stdout = File::create(&staged)?;
        let argv = [&["geometry".as_ref(), input.as_os_str()][..], markup].concat();
        run_backend(backend, &argv, Some(stdout), args.timeout_secs, &mut stderr)?;
    } else {
        let argv = [
            &["convert".as_ref(), input.as_os_str(), staged.as_os_str()][..],
            markup,
        ]
        .concat();
        run_backend(backend, &argv, None, args.timeout_secs, &mut stderr)?;
    }
    let metadata = fs::symlink_metadata(&staged).map_err(|err| {
        failure(
            "backend_output_error",
            format!("backend did not produce output: {err}"),
        )
    })?;
    if !metadata.is_file() || metadata.len() == 0 {
        return Err(failure(
            "backend_output_error",
            "backend output must be a nonempty regular file",
        ));
    }
    if output_ext == "json" {
        validate_json(&staged)?;
    }
    // Windows FlushFileBuffers requires a handle opened for writing.
    File::options()
        .read(true)
        .write(true)
        .open(&staged)?
        .sync_all()?;
    let staged = tempfile::TempPath::try_from_path(staged)?;
    let published = if args.force {
        staged.persist(output)
    } else {
        // No-clobber publication also protects against a destination created during conversion.
        staged.persist_noclobber(output)
    };
    published.map_err(|err| {
        failure(
            "publish_error",
            format!("publishing {}: {}", output.display(), err.error),
        )
    })?;
    Ok(())
}

fn run_backend(
    backend: &Path,
    args: &[&std::ffi::OsStr],
    stdout: Option<File>,
    timeout_secs: u64,
    stderr: &mut File,
) -> Result<()> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .enable_io()
        .build()?;
    let status = runtime.block_on(async {
        let mut child = tokio::process::Command::new(backend)
            .args(args)
            .stdin(Stdio::null())
            .stdout(stdout.map_or_else(Stdio::null, Stdio::from))
            .stderr(stderr.try_clone()?)
            .kill_on_drop(true)
            .spawn()
            .map_err(|err| {
                failure(
                    "backend_start_error",
                    format!("starting {}: {err}", backend.display()),
                )
            })?;
        match tokio::time::timeout(Duration::from_secs(timeout_secs), child.wait()).await {
            Ok(result) => result.map_err(Error::from),
            Err(_) => {
                child.kill().await?;
                child.wait().await?;
                Err(failure(
                    "backend_timeout",
                    format!("backend exceeded {timeout_secs} seconds"),
                ))
            }
        }
    })?;
    if status.success() {
        return Ok(());
    }
    stderr.seek(SeekFrom::Start(0))?;
    let mut diagnostic = Vec::new();
    stderr.take(8192).read_to_end(&mut diagnostic)?;
    Err(Error::Docx {
        kind: "backend_failed",
        message: format!(
            "backend exited with {status}: {}",
            String::from_utf8_lossy(&diagnostic).trim()
        ),
        backend_exit_code: status.code(),
    })
}
