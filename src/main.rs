//! tmpltr - Template-based document generation CLI

use std::io::{self, IsTerminal, Write};
use std::process::ExitCode;

use clap::{CommandFactory, Parser};
use env_logger::fmt::WriteStyle;
use log::LevelFilter;

use tmpltr::cli::commands::{
    handle_add, handle_blocks, handle_brands, handle_compile, handle_config, handle_example,
    handle_fill, handle_get, handle_init, handle_new, handle_new_template, handle_pipe,
    handle_recent, handle_schema, handle_set, handle_slots, handle_templates, handle_validate,
    handle_watch, Context,
};
use tmpltr::cli::{Cli, ColorOption, Command};
use tmpltr::error::Error;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().collect();
    // Keep clap's usual help/error behavior except machine-readable DOCX failures.
    let docx_json = args.iter().any(|arg| arg == "docx") && args.iter().any(|arg| arg == "--json");
    let cli = match Cli::try_parse_from(args) {
        Ok(cli) => cli,
        Err(err) if docx_json && err.use_stderr() => {
            tmpltr::cli::docx::print_error(&Error::Docx {
                kind: "cli_error",
                message: err.to_string(),
                backend_exit_code: None,
            });
            return ExitCode::from(1);
        }
        Err(err) => err.exit(),
    };
    let docx_json = matches!(&cli.command, Command::Docx { .. }) && cli.common.json;
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            let code = err.exit_code();
            if docx_json {
                tmpltr::cli::docx::print_error(&err);
            } else {
                let _ = writeln!(io::stderr(), "error: {}", err);
            }
            ExitCode::from(code as u8)
        }
    }
}

fn run(cli: Cli) -> Result<(), Error> {
    // DOCX transport does not need Typst registries/cache or create their directories.
    if let Command::Docx {
        command,
        wordcraft_bin,
    } = cli.command
    {
        return tmpltr::cli::docx::handle_docx(&cli.common, command, wordcraft_bin.as_deref());
    }

    // Initialize logging
    init_logging(&cli)?;

    // Create context
    let mut ctx = Context::new(cli.common.clone())?;

    // Dispatch command
    match cli.command {
        Command::Docx { .. } => unreachable!("DOCX was dispatched before creating context"),
        Command::Init(args) => handle_init(&ctx, args),
        Command::New(args) => handle_new(&ctx, args),
        Command::Example(args) => handle_example(&ctx, args),
        Command::Compile(args) => handle_compile(&mut ctx, args),
        Command::Slots(args) => handle_slots(&mut ctx, args),
        Command::Get(args) => handle_get(&mut ctx, args),
        Command::Set(args) => handle_set(&mut ctx, args),
        Command::Blocks(args) => handle_blocks(&mut ctx, args),
        Command::Validate(args) => handle_validate(&ctx, args),
        Command::Watch(args) => handle_watch(&mut ctx, args),
        Command::Templates(args) => handle_templates(&ctx, args),
        Command::Recent(args) => handle_recent(&ctx, args),
        Command::Brands { command } => handle_brands(&ctx, command),
        Command::Add { command } => handle_add(&ctx, command),
        Command::Config { command } => handle_config(&ctx, command),
        Command::NewTemplate(args) => handle_new_template(&ctx, args),
        Command::Fill(args) => handle_fill(&ctx, args),
        Command::Pipe(args) => handle_pipe(&mut ctx, args),
        Command::Schema(args) => handle_schema(&ctx, args),
        Command::Completions { shell } => {
            let mut cmd = Cli::command();
            clap_complete::generate(shell, &mut cmd, "tmpltr", &mut io::stdout());
            Ok(())
        }
    }
}

fn init_logging(cli: &Cli) -> Result<(), Error> {
    let level = cli.common.log_level();

    if level == LevelFilter::Off {
        return Ok(());
    }

    let mut builder = env_logger::Builder::from_default_env();
    builder.filter_level(level);

    let use_colors = match cli.common.color {
        ColorOption::Always => true,
        ColorOption::Never => false,
        ColorOption::Auto => {
            !cli.common.no_color
                && std::env::var_os("NO_COLOR").is_none()
                && io::stderr().is_terminal()
        }
    };

    if use_colors {
        builder.write_style(WriteStyle::Auto);
    } else {
        builder.write_style(WriteStyle::Never);
    }

    builder
        .try_init()
        .map_err(|e| Error::Config(format!("initializing logger: {}", e)))?;

    Ok(())
}
