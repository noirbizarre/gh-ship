// See `src/lib.rs` for rationale: rich miette diagnostics are
// intentionally larger than clippy's default threshold.
#![allow(clippy::result_large_err)]

use std::process::ExitCode;

use miette::Result;
use miette_console::ConsoleHandler;

use gh_ship::cli::{Cli, Command};
use gh_ship::gh::run::RunError;
use gh_ship::style::Theme;

mod commands;

/// Exit codes are part of the CLI contract: CI pipelines branch on them.
///
/// `nothing to release` is deliberately *not* a distinct code — it is a
/// success, and scripting it as a failure is the wrong default.
mod exit {
    /// Everything worked.
    pub const OK: u8 = 0;
    /// Something went wrong.
    pub const FAILURE: u8 = 1;
    /// Gave up waiting for a dispatched run that is still in flight.
    ///
    /// `EX_TEMPFAIL` from `sysexits.h`. Publication can resume on retry;
    /// prepare and preview restart. Callers can distinguish this timeout
    /// from a failed workflow without assuming every phase is resumable.
    pub const TIMEOUT: u8 = 75;
}

/// The exit code a failure maps to.
fn exit_code(report: &miette::Report) -> u8 {
    match report.downcast_ref::<RunError>() {
        Some(err) if err.is_timeout() => exit::TIMEOUT,
        _ => exit::FAILURE,
    }
}

fn main() -> ExitCode {
    // Rather than `Cli::parse()`: it also records `--color` or `--no-color`, so
    // that help and argument errors follow the choice too.
    let cli: Cli = console_colors::parse();
    let theme = Theme::auto();
    // The `init` prompts take their color from this `console` setting, whose
    // own detection knows neither the flags nor `FORCE_COLOR`.
    console::set_colors_enabled_stderr(theme.is_colored());

    let verbose = cli.verbose > 0 || std::env::var_os("RUST_BACKTRACE").is_some();
    install_diagnostic_handler(verbose, theme);

    match run(cli, theme) {
        Ok(()) => ExitCode::from(exit::OK),
        Err(report) => {
            eprintln!("{report:?}");
            ExitCode::from(exit_code(&report))
        }
    }
}

/// Install the handler that renders miette's diagnostics.
///
/// When `verbose` is set the renderer prints the full cause chain;
/// otherwise it shows only the primary diagnostic. Color comes from the
/// theme rather than the handler's own detection, which would leave
/// reports plain in GitHub Actions while the lines around them are colored.
fn install_diagnostic_handler(verbose: bool, theme: Theme) {
    // Installing only fails when a handler already exists, and `main` calls
    // this once, before any report is created.
    let _ = ConsoleHandler::builder()
        .causes(verbose)
        .color(theme.is_colored())
        .build()
        .install();
}

fn run(cli: Cli, theme: Theme) -> Result<()> {
    match &cli.command {
        Command::Run(args) => commands::run::run(&cli, args, theme),
        Command::Init(args) => commands::init::run(&cli, args, theme),
        Command::Validate(args) => commands::validate::run(&cli, args, theme),
        Command::Preview(args) => commands::preview::run(&cli, args, theme),
        Command::Prepare(args) => commands::prepare::run(&cli, args, theme),
        Command::Status(args) => commands::status::run(&cli, args, theme),
        Command::Release(args) => commands::release::run(&cli, args, theme),
        Command::Sign(args) => commands::sign::run(&cli, args, theme),
    }
}
