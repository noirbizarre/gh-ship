//! Configuration — `.github/ship.yml`.
//!
//! Convention over configuration: only `version` and `workflows.prepare`
//! are required. Everything else has a sensible default, so a minimal
//! versioned configuration is a fully working gh-ship setup.
//!
//! The raw source text is retained alongside the parsed model because
//! `serde_norway::Value` discards positions, and good diagnostics need
//! to point at the offending line.

use std::path::{Path, PathBuf};

use miette::{Diagnostic, NamedSource, SourceSpan};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::suggest;

/// The config schema version this build understands.
pub const CONFIG_VERSION: u32 = 1;

/// Default branch used to stage a release.
pub const DEFAULT_RELEASE_BRANCH: &str = "release/next";

/// Default Release PR title template.
///
/// A Conventional Commit, because **the PR title is the commit message**.
/// GitHub pre-fills the "Squash and merge" dialog from it and appends
/// `(#42)`, so this default lands in history as
/// `chore(release): 1.4.0 (#42)` — parseable by the same changelog
/// tooling (git-cliff, commitlint, semantic-release) the prepare
/// workflow already runs, and carrying its own link back to the PR.
///
/// `chore(release)` rather than `feat`/`fix`: the release commit is not
/// itself a change to the software, and typing it otherwise would make
/// the next release's changelog claim the previous release as a feature.
pub const DEFAULT_PR_TITLE: &str = "chore(release): {{ version }}";

/// Parsed configuration, plus the source it came from.
#[derive(Debug, Clone)]
pub struct Config {
    pub settings: Settings,
    pub source: Source,
}

/// The raw configuration text and its origin, kept for diagnostics.
///
/// `name` is what the diagnostic shows, not necessarily a filesystem
/// path: configuration is also parsed from strings in tests and from
/// embedded sources.
#[derive(Debug, Clone, Default)]
pub struct Source {
    pub name: String,
    pub text: String,
}

impl Source {
    pub(crate) fn named(&self) -> NamedSource<String> {
        NamedSource::new(&self.name, self.text.clone()).with_language("yaml")
    }

    pub(crate) fn locate(&self, needle: &str) -> SourceSpan {
        suggest::span_of_substring(&self.text, needle)
    }
}

/// The configuration model.
///
/// Every struct below denies unknown fields, mirroring
/// `additionalProperties: false` in `schemas/config.v1.schema.json` — a
/// typo in a config someone hand-wrote must be an error, not a silent
/// no-op. The artifact model deliberately does the opposite; see
/// [`crate::artifact::Artifact`].
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    /// Config schema version. Must be [`CONFIG_VERSION`].
    pub version: u32,

    /// Branch on which the release is staged.
    ///
    /// A MiniJinja template rendered per release line, with `branch`
    /// (the full base branch) and `match` (what a `*` in the matching
    /// [`Settings::branches`] entry captured) in context. A config with
    /// a single release line can leave it a plain string.
    #[serde(default = "default_release_branch")]
    pub release_branch: String,

    /// The base branches gh-ship releases from, one release line each.
    ///
    /// An entry is either a bare branch name — a glob if it contains
    /// `*` — or a mapping that also carries its own `release_branch`.
    /// Empty, the default, means the repository's own default branch,
    /// resolved at runtime, which is why there is no literal `main`
    /// anywhere in this model.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub branches: Vec<BranchRule>,

    /// The workflows gh-ship dispatches.
    pub workflows: Workflows,

    /// Release PR rendering.
    #[serde(default)]
    pub pull_request: PullRequestConfig,

    /// GitHub Release behaviour.
    #[serde(default)]
    pub release: ReleaseConfig,
}

/// One release line: which base branch, and optionally where it stages.
///
/// Written either as a bare branch name or as a mapping:
///
/// ```yaml
/// branches:
///   - branch: main
///     release_branch: next/release
///   - "release/*"
/// ```
///
/// The two forms mean the same thing when the mapping carries no
/// `release_branch`; the mapping exists only so that one line can
/// deviate without forcing every other line to be spelled out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BranchRule {
    /// The base branch this line releases from. A glob when it holds
    /// `*`, an exact name otherwise.
    pub branch: String,

    /// This line's `release_branch` template, overriding the top-level
    /// one. `None` means "use the top-level template".
    pub release_branch: Option<String>,
}

impl BranchRule {
    /// Whether the selector is a glob rather than an exact name.
    pub fn is_pattern(&self) -> bool {
        self.branch.contains('*')
    }
}

/// The mapping form, kept private so that `deny_unknown_fields` applies
/// to it without [`BranchRule`] having to be deserialisable two ways.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BranchRuleMapping {
    branch: String,
    #[serde(default)]
    release_branch: Option<String>,
}

impl<'de> Deserialize<'de> for BranchRule {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Entry;

        impl<'de> serde::de::Visitor<'de> for Entry {
            type Value = BranchRule;

            // This string *is* the error a user sees for a node that is
            // neither — `- [1, 2]` yields "invalid type: sequence,
            // expected <this>" — so it is written as guidance rather
            // than as a type name.
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str(
                    "a branch name, or a mapping with `branch` and an optional `release_branch`",
                )
            }

            // serde's defaults forward `visit_borrowed_str` and
            // `visit_string` here, so this one method covers every way a
            // scalar can arrive.
            fn visit_str<E: serde::de::Error>(self, value: &str) -> Result<BranchRule, E> {
                Ok(BranchRule {
                    branch: value.to_string(),
                    release_branch: None,
                })
            }

            fn visit_map<M: serde::de::MapAccess<'de>>(
                self,
                map: M,
            ) -> Result<BranchRule, M::Error> {
                let mapping = BranchRuleMapping::deserialize(
                    serde::de::value::MapAccessDeserializer::new(map),
                )?;
                Ok(BranchRule {
                    branch: mapping.branch,
                    release_branch: mapping.release_branch,
                })
            }
        }

        // `deserialize_any`, not `deserialize_str`: serde_norway
        // dispatches on the node it actually finds, and anything
        // narrower would reject the mapping form outright.
        deserializer.deserialize_any(Entry)
    }
}

impl Serialize for BranchRule {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match &self.release_branch {
            // Round-trip the short form as the short form: a config
            // written as `- main` should not come back as a mapping.
            None => serializer.serialize_str(&self.branch),
            Some(release_branch) => {
                use serde::ser::SerializeMap;
                let mut map = serializer.serialize_map(Some(2))?;
                map.serialize_entry("branch", &self.branch)?;
                map.serialize_entry("release_branch", release_branch)?;
                map.end()
            }
        }
    }
}

/// Workflows gh-ship dispatches.
///
/// These name workflows that **must** declare `on: workflow_dispatch`.
/// A `workflow_call`-only (so-called "reusable") workflow cannot be
/// dispatched by the GitHub API at all — `gh ship validate` checks this
/// so the failure surfaces at setup time, not mid-release.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Workflows {
    /// Workflow that bumps the version, writes the changelog, commits,
    /// pushes, and uploads `ship.release.json`.
    pub prepare: String,

    /// Optional workflow run after the Release PR is merged and the
    /// draft release exists — typically builds and uploads assets.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub publish: Option<String>,
}

/// Release PR rendering.
///
/// `#[serde(default)]` sits on the container rather than on each field so
/// that [`PullRequestConfig::default`] is the single source of truth: an
/// omitted key and an explicitly-defaulted struct cannot drift apart.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct PullRequestConfig {
    /// MiniJinja template for the PR title.
    pub title: String,

    /// Markdown prepended to the release notes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub header: Option<String>,

    /// Markdown appended after the release notes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub footer: Option<String>,

    /// Labels applied to the Release PR.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub labels: Vec<String>,

    /// Reuse the existing Release PR rather than opening a new one each time.
    ///
    /// On by default, so a release under review keeps its number, its comments
    /// and its review state across repeated prepares. A closed-but-unmerged PR
    /// is reopened; a merged one is left alone and a new PR is opened, since
    /// that release has shipped.
    ///
    /// Set to `false` to close any open Release PR and open a fresh one on
    /// every prepare.
    pub reuse: bool,
}

/// GitHub Release behaviour.
///
/// See [`PullRequestConfig`] for why the default lives on the container.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct ReleaseConfig {
    /// Input contract used to dispatch the publish workflow.
    pub publish_input: PublisherInput,
    /// Create the release as a draft first, then undraft after the
    /// publish workflow succeeds.
    ///
    /// This is the default because it is the only ordering that lets a
    /// publish workflow upload assets to the release *before* anyone
    /// subscribed to the repository is notified about it.
    pub draft: bool,

    /// How many times to re-run only the failed jobs of a failed publish run.
    ///
    /// Spent before [`ReleaseConfig::retry`]: it keeps the jobs that already
    /// succeeded, so it is the cheaper of the two.
    pub retry_failed_jobs: u32,

    /// How many times to re-run a failed publish run entirely.
    pub retry: u32,
}

/// The explicitly selected publish workflow input contract.
#[derive(Debug, Default, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum PublisherInput {
    #[default]
    Tag,
    Ref,
}

impl PublisherInput {
    pub fn name(self) -> &'static str {
        match self {
            Self::Tag => "tag",
            Self::Ref => "ref",
        }
    }

    pub fn value(self, tag: &str) -> String {
        match self {
            Self::Tag => tag.to_string(),
            Self::Ref => format!("refs/tags/{tag}"),
        }
    }
}

fn default_release_branch() -> String {
    DEFAULT_RELEASE_BRANCH.to_string()
}

impl Default for PullRequestConfig {
    fn default() -> Self {
        Self {
            title: DEFAULT_PR_TITLE.to_string(),
            header: None,
            footer: None,
            labels: Vec::new(),
            reuse: true,
        }
    }
}

impl Default for ReleaseConfig {
    fn default() -> Self {
        Self {
            draft: true,
            publish_input: PublisherInput::default(),
            // Opt-in: a publish workflow is not necessarily safe to run twice.
            retry_failed_jobs: 0,
            retry: 0,
        }
    }
}

/// Errors raised while loading configuration.
#[derive(Debug, Error, Diagnostic)]
pub enum ConfigError {
    #[error("no gh-ship configuration found at `{}`", path.display())]
    #[diagnostic(
        code(ship::config::missing),
        help("run `gh ship init` to create one — it takes less than a minute")
    )]
    Missing { path: PathBuf },

    #[error("failed to read `{}`", path.display())]
    #[diagnostic(code(ship::config::io), help("check the file is readable"))]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("invalid YAML in `{name}`: {message}")]
    #[diagnostic(code(ship::config::parse))]
    Parse {
        name: String,
        message: String,
        #[source_code]
        src: NamedSource<String>,
        #[label("here")]
        span: SourceSpan,
        #[help]
        help: Option<String>,
    },

    #[error("unsupported config version: {found} (expected {CONFIG_VERSION})")]
    #[diagnostic(
        code(ship::config::version),
        help("set `version: {CONFIG_VERSION}` at the top of the file")
    )]
    UnsupportedVersion {
        found: u32,
        #[source_code]
        src: NamedSource<String>,
        #[label("unsupported")]
        span: SourceSpan,
    },

    #[error("`{field}` must not be empty")]
    #[diagnostic(code(ship::config::empty))]
    EmptyField {
        field: String,
        #[source_code]
        src: NamedSource<String>,
        #[label("empty")]
        span: SourceSpan,
        #[help]
        help: Option<String>,
    },

    #[error("`{field}` is no longer a configuration key")]
    #[diagnostic(code(ship::config::removed_field), help("{help}"))]
    RemovedField {
        field: String,
        help: String,
        #[source_code]
        src: NamedSource<String>,
        #[label("remove this")]
        span: SourceSpan,
    },

    #[error("`{field}` is not a configuration key here")]
    #[diagnostic(code(ship::config::wrong_key), help("{help}"))]
    WrongKey {
        field: String,
        help: String,
        #[source_code]
        src: NamedSource<String>,
        #[label("not this one")]
        span: SourceSpan,
    },

    #[error("invalid branch pattern `{pattern}`: {reason}")]
    #[diagnostic(code(ship::config::branch_pattern), help("{help}"))]
    BranchPattern {
        pattern: String,
        reason: String,
        help: String,
        #[source_code]
        src: NamedSource<String>,
        #[label("here")]
        span: SourceSpan,
    },

    #[error("`branches` lists `{entry}` twice")]
    #[diagnostic(
        code(ship::config::duplicate_branch),
        help("the first match wins, so the second entry is dead — remove one")
    )]
    DuplicateBranch {
        entry: String,
        #[source_code]
        src: NamedSource<String>,
        #[label("duplicate")]
        span: SourceSpan,
    },
}

impl Config {
    /// Load configuration from `path`.
    pub fn load(path: &Path) -> Result<Self, ConfigError> {
        if !path.exists() {
            return Err(ConfigError::Missing {
                path: path.to_path_buf(),
            });
        }
        let text = std::fs::read_to_string(path).map_err(|source| ConfigError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        Self::parse(&path.display().to_string(), &text)
    }

    /// Parse configuration from text.
    pub fn parse(name: &str, text: &str) -> Result<Self, ConfigError> {
        let source = Source {
            name: name.to_string(),
            text: text.to_string(),
        };

        let settings: Settings = serde_norway::from_str(text).map_err(|e| {
            let message = e.to_string();
            // `base_branch` was folded into `branches`, and
            // `deny_unknown_fields` would report it as an anonymous typo.
            // A removed key deserves its migration instructions.
            if message.contains("unknown field `base_branch`") {
                return ConfigError::RemovedField {
                    field: "base_branch".into(),
                    help: "`base_branch` was replaced by `branches`, which lists every base \
                           branch gh-ship releases from. Write `branches: [develop]`."
                        .into(),
                    src: source.named(),
                    span: source.locate("base_branch:"),
                };
            }
            // `match` is the name of the template variable, so it is the
            // key a user is most likely to reach for when writing a
            // release line. Say where it went rather than listing the
            // expected fields and leaving them to guess.
            if message.contains("unknown field `match`") {
                return ConfigError::WrongKey {
                    field: "match".into(),
                    help: "the selector key is `branch`: write `- branch: release/*`. \
                           `{{ match }}` is the template variable holding what the `*` captured."
                        .into(),
                    src: source.named(),
                    span: source.locate("match:"),
                };
            }
            ConfigError::Parse {
                name: name.to_string(),
                help: parse_help(&message),
                message,
                src: source.named(),
                span: e
                    .location()
                    .map(|l| SourceSpan::from((l.index(), 1)))
                    .unwrap_or_else(|| SourceSpan::from((0, 0))),
            }
        })?;

        let config = Self { settings, source };
        config.check()?;
        Ok(config)
    }

    /// Structural checks that serde cannot express.
    fn check(&self) -> Result<(), ConfigError> {
        let s = &self.settings;

        if s.version != CONFIG_VERSION {
            return Err(ConfigError::UnsupportedVersion {
                found: s.version,
                src: self.source.named(),
                span: self.source.locate(&format!("version: {}", s.version)),
            });
        }

        if s.workflows.prepare.trim().is_empty() {
            return Err(ConfigError::EmptyField {
                field: "workflows.prepare".into(),
                src: self.source.named(),
                span: self.source.locate("prepare:"),
                help: Some(
                    "name the workflow that prepares the release, e.g. `prepare: prepare-release`"
                        .into(),
                ),
            });
        }

        if s.release_branch.trim().is_empty() {
            return Err(ConfigError::EmptyField {
                field: "release_branch".into(),
                src: self.source.named(),
                span: self.source.locate("release_branch:"),
                help: Some(format!(
                    "omit it to use the default, `{DEFAULT_RELEASE_BRANCH}`"
                )),
            });
        }

        for (field, value) in [
            ("workflows.publish", s.workflows.publish.as_deref()),
            ("pull_request.title", Some(s.pull_request.title.as_str())),
        ]
        .into_iter()
        .chain(
            s.pull_request
                .labels
                .iter()
                .map(|label| ("pull_request.labels", Some(label.as_str()))),
        ) {
            if value.is_some_and(|v| v.trim().is_empty()) {
                return Err(ConfigError::EmptyField {
                    field: field.into(),
                    src: self.source.named(),
                    span: self
                        .source
                        .locate(field.rsplit('.').next().unwrap_or(field)),
                    help: Some("provide a non-empty value, or omit the optional setting".into()),
                });
            }
        }

        self.check_branches()?;

        Ok(())
    }

    /// Shape checks for `branches`.
    ///
    /// Only the checks that need no templating live here; whether the
    /// `release_branch` template compiles, and whether it actually
    /// varies per line, belong to [`crate::branches::check`] so that
    /// this module stays free of MiniJinja.
    fn check_branches(&self) -> Result<(), ConfigError> {
        let mut seen: Vec<&str> = Vec::new();

        for (i, rule) in self.settings.branches.iter().enumerate() {
            let entry = rule.branch.as_str();

            if entry.trim().is_empty() {
                return Err(ConfigError::EmptyField {
                    field: format!("branches[{i}].branch"),
                    src: self.source.named(),
                    span: self.source.locate("branches:"),
                    help: Some(
                        "each entry is a base branch name, or a glob such as `release/*`".into(),
                    ),
                });
            }

            if entry.matches('*').count() > 1 {
                return Err(ConfigError::BranchPattern {
                    pattern: entry.to_string(),
                    reason: "a pattern may contain at most one `*`".into(),
                    help: "`*` captures the part of the branch name that varies, and \
                           `{{ match }}` is a single value — split this into several entries"
                        .into(),
                    src: self.source.named(),
                    span: self.source.locate(entry),
                });
            }

            if let Some(release_branch) = &rule.release_branch
                && release_branch.trim().is_empty()
            {
                return Err(ConfigError::EmptyField {
                    field: format!("branches[{i}].release_branch"),
                    src: self.source.named(),
                    span: self.source.locate(entry),
                    help: Some(
                        "drop the key to fall back to the top-level `release_branch`".into(),
                    ),
                });
            }

            // Keyed on the selector, not the whole rule: `- main` and
            // `- {branch: main}` are the same line, and the second would
            // never be reached.
            if seen.contains(&entry) {
                return Err(ConfigError::DuplicateBranch {
                    entry: entry.to_string(),
                    src: self.source.named(),
                    span: self.source.locate(entry),
                });
            }
            seen.push(entry);
        }

        Ok(())
    }

    /// Convenience accessors.
    ///
    /// This is the top-level `release_branch` *template*, not a branch
    /// name. Prefer [`Config::release_branch_template_for`], which
    /// accounts for a line overriding it.
    pub fn release_branch_template(&self) -> &str {
        &self.settings.release_branch
    }

    /// The `release_branch` template that applies to a release line.
    ///
    /// The single place that decides between a line's own template and
    /// the top-level one, so that reporting and resolution cannot
    /// disagree about which is in force.
    pub fn release_branch_template_for(&self, entry: Option<usize>) -> &str {
        entry
            .and_then(|i| self.settings.branches.get(i))
            .and_then(|rule| rule.release_branch.as_deref())
            .unwrap_or(&self.settings.release_branch)
    }

    /// The configured release lines, empty when the repository default
    /// branch is the only one.
    pub fn branches(&self) -> &[BranchRule] {
        &self.settings.branches
    }

    /// The base branches, in configuration order.
    pub fn selectors(&self) -> Vec<&str> {
        self.settings
            .branches
            .iter()
            .map(|rule| rule.branch.as_str())
            .collect()
    }

    /// Whether explicit release lines are configured.
    ///
    /// This is the switch that turns on base-branch detection: without
    /// it there is nothing to select, so the repository default branch
    /// is as good an answer as it ever was.
    pub fn has_branches(&self) -> bool {
        !self.settings.branches.is_empty()
    }

    pub fn prepare_workflow(&self) -> &str {
        &self.settings.workflows.prepare
    }

    pub fn publish_workflow(&self) -> Option<&str> {
        self.settings.workflows.publish.as_deref()
    }

    pub fn pull_request(&self) -> &PullRequestConfig {
        &self.settings.pull_request
    }

    pub fn release(&self) -> &ReleaseConfig {
        &self.settings.release
    }
}

/// Turn serde_norway's terse messages into something actionable.
fn parse_help(message: &str) -> Option<String> {
    if message.contains("unknown field") {
        // serde already lists the expected fields, but a reader still has
        // to scan them for the one they meant. Name it when we can — the
        // config is the file most likely to be hand-typed, and the other
        // two validators have offered suggestions all along.
        let docs = "see https://noirbizarre.github.io/gh-ship/configuration/ for the full schema";
        return Some(match unknown_field_suggestion(message) {
            Some(hint) => format!("{hint} ({docs})"),
            None => docs.to_string(),
        });
    }
    if message.contains("missing field `workflows`") {
        return Some(
            "add a `workflows:` block naming the workflow that prepares your release".into(),
        );
    }
    if message.contains("missing field `prepare`") {
        return Some("`workflows.prepare` is the only required workflow".into());
    }
    if message.contains("missing field `version`") {
        return Some(format!("start the file with `version: {CONFIG_VERSION}`"));
    }
    None
}

/// Recover a "did you mean?" from serde's own unknown-field message.
///
/// serde spells it `unknown field `x`, expected one of `a`, `b``, which
/// carries both halves we need. Reading them back out is less pleasant
/// than being handed the field list, but it is the only way to keep the
/// suggestion correct for every struct in the model — including the
/// nested ones — without maintaining a second copy of every key.
fn unknown_field_suggestion(message: &str) -> Option<String> {
    let quoted = |s: &str| -> Vec<String> {
        s.split('`')
            .skip(1)
            .step_by(2)
            .map(str::to_string)
            .collect()
    };

    let (found, expected) = message.split_once(", expected ")?;
    let field = quoted(found.split_once("unknown field")?.1)
        .into_iter()
        .next()?;
    suggest::did_you_mean(&field, &quoted(expected))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINIMAL: &str = "version: 1\nworkflows:\n  prepare: prepare-release\n";

    fn parse(text: &str) -> Result<Config, ConfigError> {
        Config::parse(".github/ship.yml", text)
    }

    #[test]
    fn minimal_config_is_enough() {
        let c = parse(MINIMAL).unwrap();
        assert_eq!(c.prepare_workflow(), "prepare-release");
        assert_eq!(c.release_branch_template(), DEFAULT_RELEASE_BRANCH);
        assert_eq!(c.publish_workflow(), None);
        assert_eq!(c.settings.pull_request.title, DEFAULT_PR_TITLE);
        assert!(c.settings.release.draft, "draft-first is the default");
        assert!(
            !c.has_branches(),
            "no branches means the repo default branch"
        );
    }

    #[test]
    fn full_config_round_trips() {
        let text = r#"
version: 1
release_branch: release/staging
branches: [develop]
workflows:
  prepare: prepare-release
  publish: publish-release
pull_request:
  title: "Ship {{ version }}"
  header: |
    Heads up.
  footer: |
    Bye.
  labels: [release, automated]
release:
  draft: false
"#;
        let c = parse(text).unwrap();
        assert_eq!(c.release_branch_template(), "release/staging");
        assert_eq!(c.selectors(), ["develop"]);
        assert_eq!(c.publish_workflow(), Some("publish-release"));
        assert_eq!(c.settings.pull_request.title, "Ship {{ version }}");
        assert_eq!(
            c.settings.pull_request.header.as_deref(),
            Some("Heads up.\n")
        );
        assert_eq!(c.settings.pull_request.labels, ["release", "automated"]);
        assert!(c.settings.pull_request.reuse, "reuse defaults to true");
        assert!(!c.settings.release.draft);
    }

    #[test]
    fn parses_several_release_lines() {
        let text = "version: 1\nbranches: [main, \"release/*\"]\nrelease_branch: \"next/{{ match }}\"\nworkflows:\n  prepare: x\n";
        let c = parse(text).unwrap();
        assert_eq!(c.selectors(), ["main", "release/*"]);
        assert!(c.has_branches());
    }

    #[test]
    fn base_branch_explains_its_replacement() {
        let e = parse("version: 1\nbase_branch: develop\nworkflows:\n  prepare: x\n").unwrap_err();
        let ConfigError::RemovedField { field, help, .. } = &e else {
            panic!("expected RemovedField, got {e:?}")
        };
        assert_eq!(field, "base_branch");
        assert!(help.contains("branches: [develop]"), "{help}");
    }

    #[test]
    fn rejects_a_pattern_with_several_wildcards() {
        let e = parse("version: 1\nbranches: [\"a*b*c\"]\nworkflows:\n  prepare: x\n").unwrap_err();
        let ConfigError::BranchPattern { pattern, .. } = &e else {
            panic!("expected BranchPattern, got {e:?}")
        };
        assert_eq!(pattern, "a*b*c");
    }

    #[test]
    fn rejects_a_duplicated_branch() {
        let e =
            parse("version: 1\nbranches: [main, main]\nworkflows:\n  prepare: x\n").unwrap_err();
        assert!(matches!(e, ConfigError::DuplicateBranch { .. }), "{e:?}");
    }

    #[test]
    fn rejects_an_empty_branch_entry() {
        let e = parse("version: 1\nbranches: [\"  \"]\nworkflows:\n  prepare: x\n").unwrap_err();
        let ConfigError::EmptyField { field, .. } = &e else {
            panic!("expected EmptyField, got {e:?}")
        };
        assert_eq!(field, "branches[0].branch");
    }

    #[test]
    fn a_mapping_entry_may_carry_its_own_release_branch() {
        let text = "version: 1\nrelease_branch: \"next/{{ match }}\"\nbranches:\n  - branch: main\n    release_branch: next/release\n  - \"release/*\"\nworkflows:\n  prepare: x\n";
        let c = parse(text).unwrap();
        assert_eq!(c.selectors(), ["main", "release/*"]);
        assert_eq!(
            c.settings.branches[0].release_branch.as_deref(),
            Some("next/release")
        );
        assert_eq!(
            c.settings.branches[1].release_branch, None,
            "the plain form carries no override"
        );
        assert_eq!(c.release_branch_template_for(Some(0)), "next/release");
        assert_eq!(
            c.release_branch_template_for(Some(1)),
            "next/{{ match }}",
            "a line without an override falls back to the top level"
        );
        assert_eq!(c.release_branch_template_for(None), "next/{{ match }}");
    }

    #[test]
    fn the_two_entry_forms_mean_the_same_thing() {
        let plain = parse("version: 1\nbranches: [main]\nworkflows:\n  prepare: x\n").unwrap();
        let mapping =
            parse("version: 1\nbranches:\n  - branch: main\nworkflows:\n  prepare: x\n").unwrap();
        assert_eq!(plain.settings.branches, mapping.settings.branches);
    }

    #[test]
    fn match_is_pointed_back_at_branch() {
        // `match` is the template variable, so it is the key a user is
        // most likely to reach for.
        let e = parse("version: 1\nbranches:\n  - match: main\nworkflows:\n  prepare: x\n")
            .unwrap_err();
        let ConfigError::WrongKey { field, help, .. } = &e else {
            panic!("expected WrongKey, got {e:?}")
        };
        assert_eq!(field, "match");
        assert!(help.contains("`branch`"), "{help}");
    }

    #[test]
    fn a_mapping_entry_requires_a_branch() {
        let e = parse("version: 1\nbranches:\n  - release_branch: x\nworkflows:\n  prepare: x\n")
            .unwrap_err();
        assert!(e.to_string().contains("branch"), "{e}");
    }

    #[test]
    fn rejects_an_unknown_entry_key() {
        let e = parse(
            "version: 1\nbranches:\n  - branch: main\n    bogus: 1\nworkflows:\n  prepare: x\n",
        )
        .unwrap_err();
        assert!(e.to_string().contains("unknown field"), "{e}");
    }

    #[test]
    fn rejects_an_entry_that_is_neither_a_name_nor_a_mapping() {
        let e = parse("version: 1\nbranches:\n  - [a, b]\nworkflows:\n  prepare: x\n").unwrap_err();
        // `expecting()` is the whole message here, so it has to read as
        // guidance rather than as a type name.
        assert!(e.to_string().contains("a branch name, or a mapping"), "{e}");
    }

    #[test]
    fn rejects_an_empty_release_branch_override() {
        let e = parse(
            "version: 1\nbranches:\n  - branch: main\n    release_branch: \"\"\nworkflows:\n  prepare: x\n",
        )
        .unwrap_err();
        let ConfigError::EmptyField { field, .. } = &e else {
            panic!("expected EmptyField, got {e:?}")
        };
        assert_eq!(field, "branches[0].release_branch");
    }

    #[test]
    fn the_two_forms_cannot_name_the_same_branch_twice() {
        let e = parse(
            "version: 1\nbranches:\n  - main\n  - branch: main\n    release_branch: x\nworkflows:\n  prepare: x\n",
        )
        .unwrap_err();
        assert!(matches!(e, ConfigError::DuplicateBranch { .. }), "{e:?}");
    }

    #[test]
    fn entries_round_trip_through_their_written_form() {
        // Nothing in the binary serialises `Settings` today, so without
        // this the custom `Serialize` would rot unnoticed.
        let rules = vec![
            BranchRule {
                branch: "main".into(),
                release_branch: None,
            },
            BranchRule {
                branch: "release/*".into(),
                release_branch: Some("next/{{ match }}".into()),
            },
        ];
        let yaml = serde_norway::to_string(&rules).expect("entries serialise");
        assert!(
            yaml.contains("- main\n"),
            "the short form stays short: {yaml}"
        );
        assert!(yaml.contains("branch: release/*"), "{yaml}");
        let back: Vec<BranchRule> = serde_norway::from_str(&yaml).expect("entries parse back");
        assert_eq!(back, rules);
    }

    #[test]
    fn rejects_unknown_top_level_field() {
        let e = parse("version: 1\nworkflows:\n  prepare: x\nevents:\n  foo: bar\n").unwrap_err();
        let msg = e.to_string();
        assert!(msg.contains("unknown field"), "{msg}");
    }

    /// A typo should be named, not merely reported.
    #[test]
    fn suggests_the_key_a_typo_was_reaching_for() {
        let e = parse("version: 1\nrelease_brach: next\nworkflows:\n  prepare: x\n").unwrap_err();
        let help = miette::Diagnostic::help(&e)
            .map(|h| h.to_string())
            .unwrap_or_default();
        assert!(help.contains("did you mean `release_branch`?"), "{help}");
    }

    /// Suggestions must reach the nested structs too — serde's message
    /// carries whichever field list applies, so nothing is hardcoded.
    #[test]
    fn suggests_a_nested_key() {
        let e = parse("version: 1\nworkflows:\n  prepar: x\n").unwrap_err();
        let help = miette::Diagnostic::help(&e)
            .map(|h| h.to_string())
            .unwrap_or_default();
        assert!(help.contains("did you mean `prepare`?"), "{help}");
    }

    /// An unrelated key gets the docs link and no invented suggestion.
    #[test]
    fn does_not_invent_a_suggestion() {
        let e = parse("version: 1\nworkflows:\n  prepare: x\nevents:\n  foo: bar\n").unwrap_err();
        let help = miette::Diagnostic::help(&e)
            .map(|h| h.to_string())
            .unwrap_or_default();
        assert!(!help.contains("did you mean"), "{help}");
        assert!(help.contains("configuration/"), "{help}");
    }

    #[test]
    fn rejects_unsupported_version() {
        let e = parse("version: 99\nworkflows:\n  prepare: x\n").unwrap_err();
        assert!(matches!(
            e,
            ConfigError::UnsupportedVersion { found: 99, .. }
        ));
    }

    #[test]
    fn requires_a_prepare_workflow() {
        let e = parse("version: 1\nworkflows: {}\n").unwrap_err();
        assert!(e.to_string().contains("prepare"), "{e}");
    }

    #[test]
    fn rejects_empty_prepare_workflow() {
        let e = parse("version: 1\nworkflows:\n  prepare: \"  \"\n").unwrap_err();
        assert!(matches!(e, ConfigError::EmptyField { .. }));
    }

    #[test]
    fn rejects_empty_release_branch() {
        let e = parse("version: 1\nrelease_branch: \"\"\nworkflows:\n  prepare: x\n").unwrap_err();
        let ConfigError::EmptyField { field, help, .. } = &e else {
            panic!("expected EmptyField, got {e:?}")
        };
        assert_eq!(field, "release_branch");
        assert!(help.as_ref().unwrap().contains(DEFAULT_RELEASE_BRANCH));
    }

    #[test]
    fn syntax_errors_carry_a_position() {
        let e = parse("version: 1\nworkflows:\n\tprepare: x\n").unwrap_err();
        assert!(matches!(e, ConfigError::Parse { .. }), "{e:?}");
    }

    #[test]
    fn missing_file_suggests_init() {
        let e = Config::load(Path::new("/nonexistent/ship.yml")).unwrap_err();
        let help = miette::Diagnostic::help(&e).unwrap().to_string();
        assert!(help.contains("gh ship init"), "{help}");
    }

    #[test]
    fn missing_workflows_block_is_explained() {
        let e = parse("version: 1\n").unwrap_err();
        let ConfigError::Parse { help, .. } = &e else {
            panic!("expected Parse, got {e:?}")
        };
        assert!(help.as_ref().unwrap().contains("workflows:"), "{help:?}");
    }
}
