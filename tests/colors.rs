//! When the real binary writes ANSI escapes, and when it must not.
//!
//! Every stream here is a pipe, so color only appears when a flag, a variable
//! or GitHub Actions asks for it.

mod common;

use common::{CHANGED_ARTIFACT, GhStub, MINIMAL_CONFIG, Outcome, Repo, fixture_path, ship};

const VALID: &str = "artifacts/valid/full.json";
const INVALID: &str = "artifacts/invalid/empty-object.json";

/// Validate a fixture with the given variables and global flags.
fn validate(fixture: &str, env: &[(&str, &str)], flags: &[&str]) -> Outcome {
    let mut cmd = ship();
    // The harness disables color for every other test.
    cmd.env_remove("NO_COLOR");
    Outcome::run(
        cmd.envs(env.iter().copied())
            .args(flags)
            .arg("validate")
            .arg(fixture_path(fixture)),
    )
}

fn is_colored(text: &str) -> bool {
    text.contains('\u{1b}')
}

#[test]
fn piped_output_is_plain_by_default() {
    assert!(!is_colored(validate(VALID, &[], &[]).diagnostics()));
    assert!(!is_colored(validate(INVALID, &[], &[]).diagnostics()));
}

/// Log lines and error reports are rendered by different crates, so each
/// setting is checked on both.
#[test]
fn log_lines_and_error_reports_follow_the_same_settings() {
    type Case = (
        &'static [(&'static str, &'static str)],
        &'static [&'static str],
        bool,
    );
    let cases: &[Case] = &[
        (&[("FORCE_COLOR", "1")], &[], true),
        (&[("CLICOLOR_FORCE", "1")], &[], true),
        // The most specific request wins, as it does in other tools.
        (&[("CLICOLOR_FORCE", "1"), ("CLICOLOR", "0")], &[], true),
        (&[("GITHUB_ACTIONS", "true")], &[], true),
        (&[], &["--color"], true),
        (&[("NO_COLOR", "1")], &["--color"], true),
        (&[("NO_COLOR", "1"), ("FORCE_COLOR", "1")], &[], false),
        (&[("NO_COLOR", "1"), ("GITHUB_ACTIONS", "true")], &[], false),
        (&[("FORCE_COLOR", "1")], &["--no-color"], false),
        (&[("GITHUB_ACTIONS", "true")], &["--no-color"], false),
    ];

    for (env, flags, expected) in cases {
        for (fixture, code) in [(VALID, 0), (INVALID, 1)] {
            let out = validate(fixture, env, flags);
            assert_eq!(out.code, code, "{}", out.diagnostics());
            assert_eq!(
                is_colored(out.diagnostics()),
                *expected,
                "{env:?} {flags:?} {fixture}: {}",
                out.diagnostics()
            );
        }
    }
}

#[test]
fn color_and_no_color_cannot_be_combined() {
    let out = validate(VALID, &[], &["--color", "--no-color"]);
    assert_eq!(out.code, 2, "{}", out.diagnostics());
}

/// `gh ship preview --json | jq` has to work in a workflow, where stderr is
/// colored, and with `--color`.
#[test]
fn redirected_json_is_compact_and_never_colored() {
    let stub = GhStub::new().artifact(CHANGED_ARTIFACT);
    let repo = Repo::new(MINIMAL_CONFIG, stub)
        .in_ci("main")
        // An empty value counts as unset, which undoes the harness default.
        .with_env("NO_COLOR", "")
        .with_env("FORCE_COLOR", "1");

    for command in ["preview", "status"] {
        let out = repo.ship(&[command, "--json", "--color"]);
        assert_eq!(out.code, 0, "{}", out.diagnostics());
        assert!(!is_colored(&out.stdout), "{}", out.stdout);
        assert!(out.stdout.ends_with("}\n"), "{:?}", out.stdout);
        assert_eq!(out.stdout.lines().count(), 1, "{}", out.stdout);
        serde_json::from_str::<serde_json::Value>(&out.stdout).expect("valid JSON");
    }
}

/// Clap's default help is only bold and underlined, which looks uncolored.
#[test]
fn help_is_colored_for_every_command() {
    for args in [&["--help"][..], &["prepare", "--help"]] {
        let help = |flag: &str| {
            let mut cmd = ship();
            cmd.env_remove("NO_COLOR");
            Outcome::run(cmd.arg(flag).args(args)).stdout
        };
        // Bold yellow headings.
        assert!(
            help("--color").contains("\u{1b}[1m\u{1b}[33mOptions:"),
            "{}",
            help("--color")
        );
        assert!(!is_colored(&help("--no-color")));
    }
}
