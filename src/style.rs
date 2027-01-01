//! Centralised terminal styling helpers.
//!
//! All colour decisions live behind a [`Theme`]. Callers obtain a theme
//! once (typically [`Theme::auto`] in `main`) and pass it to the logger;
//! tests use [`Theme::plain`] for deterministic, copy-paste-friendly
//! output.
//!
//! The module deliberately avoids spinners, animations, and any other
//! non-deterministic rendering: output is a single, append-only stream
//! that reads identically in a terminal, a CI log, and a redirected
//! file. This matters because `gh ship` spends most of its time waiting
//! on GitHub Actions, and those waits are logged, not animated.

use std::ffi::OsStr;

use console::Style;
use console_colors::{ColorSupport, Source, Stream, detect_stream};

/// Visual theme for log output.
///
/// A theme is just a flag plus a small palette: when `colored` is
/// `false`, every helper returns its input unchanged, so the same
/// formatting code paths are used in both modes.
#[derive(Debug, Clone, Copy)]
pub struct Theme {
    colored: bool,
}

impl Theme {
    /// A theme that emits plain ASCII only.
    ///
    /// This is what tests, `--no-color` and `NO_COLOR` runs use. The output is
    /// byte-for-byte stable and safe to embed in golden files.
    pub const fn plain() -> Self {
        Self { colored: false }
    }

    /// A theme that always emits ANSI escapes.
    pub const fn colored() -> Self {
        Self { colored: true }
    }

    /// Pick a theme from `--color` / `--no-color` and the environment.
    ///
    /// See [`has_color`] for the rules. The flags only count once
    /// `console_colors::parse` has recorded them, so call this after it.
    pub fn auto() -> Self {
        Self {
            colored: has_color(
                // Every human-facing line goes to stderr; stdout is for payloads.
                detect_stream(Stream::Stderr),
                std::env::var_os("GITHUB_ACTIONS").as_deref(),
            ),
        }
    }

    /// Whether this theme emits ANSI escapes.
    pub fn is_colored(self) -> bool {
        self.colored
    }

    fn paint(self, s: &str, style: Style) -> String {
        if self.colored {
            // `console` otherwise checks stdout, which is usually the wrong
            // stream here, and the theme has already decided.
            style.force_styling(true).apply_to(s).to_string()
        } else {
            s.to_string()
        }
    }

    // --- Palette ---------------------------------------------------------

    /// Dimmed text — separators and ancillary detail.
    pub fn dim(self, s: &str) -> String {
        self.paint(s, Style::new().dim())
    }

    /// A subject being acted on (workflow name, branch, tag) — bold.
    pub fn subject(self, s: &str) -> String {
        self.paint(s, Style::new().bold())
    }

    /// Success marker (`✔`) — green + bold.
    pub fn success(self, s: &str) -> String {
        self.paint(s, Style::new().green().bold())
    }

    /// Failure marker (`✘`) — red + bold.
    pub fn failure(self, s: &str) -> String {
        self.paint(s, Style::new().red().bold())
    }

    /// In-progress marker (`▶`) — blue + bold.
    pub fn running(self, s: &str) -> String {
        self.paint(s, Style::new().blue().bold())
    }

    /// Warning text (`⚠`) — yellow.
    pub fn warning(self, s: &str) -> String {
        self.paint(s, Style::new().yellow())
    }

    /// Skipped / no-op — dimmed.
    pub fn skipped(self, s: &str) -> String {
        self.paint(s, Style::new().dim())
    }

    /// A URL — underlined so it stands out as clickable.
    pub fn url(self, s: &str) -> String {
        self.paint(s, Style::new().blue().underlined())
    }

    /// A field key in a key/value listing — dimmed.
    pub fn key(self, s: &str) -> String {
        self.paint(s, Style::new().dim())
    }
}

/// Decide whether to emit ANSI escapes.
///
/// `console-colors` applies the flags, the environment variables and the
/// terminal detection. This adds one rule: a stream that is plain only because
/// it is not a terminal is colored in GitHub Actions, which gives every process
/// a pipe but renders ANSI in its logs.
///
/// Checking [`Source::NotATerminal`] is what keeps explicit settings in charge:
/// `--no-color`, `NO_COLOR`, `FORCE_COLOR=0` and `CLICOLOR=0` report another
/// source. `GITHUB_ACTIONS` specifically, not a generic `CI`: plenty of CI
/// systems capture output that no one will ever render.
fn has_color(support: ColorSupport, github_actions: Option<&OsStr>) -> bool {
    support.has_color()
        || (support.source() == Source::NotATerminal
            && github_actions.is_some_and(|value| value == "true"))
}

impl Default for Theme {
    fn default() -> Self {
        Self::plain()
    }
}

#[cfg(test)]
mod tests {
    use console_colors::{ColorChoice, Context, detect_with};

    use super::*;

    #[test]
    fn plain_theme_returns_input_unchanged() {
        let t = Theme::plain();
        assert_eq!(t.dim("x"), "x");
        assert_eq!(t.success("ok"), "ok");
        assert_eq!(t.failure("nope"), "nope");
        assert_eq!(t.warning("careful"), "careful");
        assert_eq!(t.skipped("zzz"), "zzz");
        assert_eq!(t.subject("release/next"), "release/next");
        assert_eq!(t.url("https://example.com"), "https://example.com");
        assert!(!t.is_colored());
    }

    #[test]
    fn colored_theme_wraps_with_ansi() {
        let t = Theme::colored();
        let s = t.success("ok");
        assert!(s.starts_with("\x1b["), "missing CSI: {s:?}");
        assert!(s.ends_with("\x1b[0m"), "missing reset: {s:?}");
        assert!(s.contains("ok"), "payload missing: {s:?}");
        assert!(t.is_colored());
    }

    #[test]
    fn colored_helpers_use_distinct_codes() {
        let t = Theme::colored();
        assert_ne!(t.success("x"), t.failure("x"));
        assert_ne!(t.success("x"), t.warning("x"));
        assert_ne!(t.running("x"), t.url("x"));
        assert_ne!(t.dim("x"), t.subject("x"));
    }

    // --- GitHub Actions ----------------------------------------------------
    //
    // `console-colors` tests its own precedence. These cover the rule added on
    // top of it, and describe the environment with a `Context` because setting
    // real variables would race the rest of the suite.

    fn in_actions(context: Context) -> bool {
        has_color(detect_with(&context), Some(OsStr::new("true")))
    }

    /// Terminal detection alone would leave every workflow log monochrome.
    #[test]
    fn github_actions_gets_color_without_a_terminal() {
        assert!(in_actions(Context::new()));
    }

    #[test]
    fn a_pipe_outside_github_actions_stays_plain() {
        assert!(!has_color(detect_with(&Context::new()), None));
    }

    #[test]
    fn only_github_actions_set_to_true_counts() {
        for value in ["", "false", "1"] {
            assert!(
                !has_color(detect_with(&Context::new()), Some(OsStr::new(value))),
                "GITHUB_ACTIONS={value:?} must not enable color"
            );
        }
    }

    /// The integration harness sets `NO_COLOR=1`, and CI sets
    /// `GITHUB_ACTIONS=true`. If the latter won, every snapshot would sprout
    /// escape codes the moment the suite ran in CI.
    #[test]
    fn every_explicit_opt_out_beats_github_actions() {
        for (name, value) in [("NO_COLOR", "1"), ("FORCE_COLOR", "0"), ("CLICOLOR", "0")] {
            assert!(
                !in_actions(Context::new().var(name, value)),
                "{name}={value} must disable color"
            );
        }
        assert!(
            !in_actions(Context::new().choice(ColorChoice::Never)),
            "--no-color must disable color"
        );
    }

    #[test]
    fn a_color_terminal_gets_color_outside_github_actions() {
        let context = Context::new().terminal(true).var("TERM", "xterm-256color");
        assert!(has_color(detect_with(&context), None));
    }
}
