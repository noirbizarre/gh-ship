//! Shared orchestration used by `preview`, `prepare` and `release`.
//!
//! The lifecycle commands all need the same few things: a resolved
//! repository, a dispatched workflow, a correlated run, and a validated
//! artifact. Keeping that sequence in one place means the three commands
//! cannot drift in how they wait, how they report, or how strictly they
//! validate.

use std::collections::HashSet;
use std::io::Write;
use std::path::PathBuf;

use miette::{Diagnostic, Result};
use serde::Serialize;
use thiserror::Error;

use gh_ship::artifact::validate;
use gh_ship::artifact::{ARTIFACT_FILE, ARTIFACT_NAME, Artifact};
use gh_ship::branches::{self, Line};
use gh_ship::cli::Cli;
use gh_ship::config::Config;
use gh_ship::detect::{self, Detected, Origin};
use gh_ship::gh::repo::{self, Repository};
use gh_ship::gh::run::{self, Deadline, Run};
use gh_ship::gh::workflow::WorkflowRef;
use gh_ship::gh::{Gh, workflow};
use gh_ship::logger;
use gh_ship::style::Theme;

use super::repo_root;

/// Everything that can go wrong between a run succeeding and gh-ship
/// holding its artifact.
///
/// These live here rather than in [`gh_ship::artifact`] because they are
/// about *transport* — tempdirs, `gh run download`, workflow-artifact
/// layout — and the artifact module is deliberately free of any GitHub,
/// network or filesystem coupling beyond reading a single file.
#[derive(Debug, Error, Diagnostic)]
pub enum ArtifactFetchError {
    #[error("could not create a temporary directory: {source}")]
    #[diagnostic(code(ship::artifact::tempdir))]
    Tempdir {
        #[source]
        source: std::io::Error,
    },

    #[error("could not download the `{ARTIFACT_NAME}` artifact: {message}")]
    #[diagnostic(code(ship::artifact::download), help("{help}"))]
    Download { message: String, help: String },

    #[error("`{ARTIFACT_FILE}` not found in the artifact")]
    #[diagnostic(code(ship::artifact::missing_file), help("{help}"))]
    MissingFile { help: String },

    #[error("could not read the downloaded `{ARTIFACT_FILE}`: {source}")]
    #[diagnostic(code(ship::artifact::read))]
    Read {
        #[source]
        source: std::io::Error,
    },
}

/// Everything the lifecycle commands resolve up front.
pub struct Context {
    pub gh: Gh,
    pub config: Config,
    pub repository: Repository,
    pub theme: Theme,
    /// Repository root, derived from the config path.
    ///
    /// Workflow discovery must not depend on the current directory: with
    /// `--repo`, or when run from a subdirectory, a CWD-relative lookup
    /// silently finds nothing and the raw config string ends up on the
    /// wire instead of a filename.
    pub root: PathBuf,
    /// The release line this invocation is working on.
    ///
    /// Resolved once, here, so that no command has to know whether the
    /// repository has one release line or five.
    line: Line,
    origin: Origin,
}

/// Resolve the repository and return a `gh` invoker scoped to it.
///
/// `gh api` cannot take `--repo`, so the repository has to be resolved into
/// the URL path before anything else. From here on the repository is known,
/// so the `gh api` helpers read it off the invoker instead of having it
/// threaded through every call.
///
/// Every command that talks to GitHub starts here: through [`Context::load`]
/// for the lifecycle commands, and directly for `sign`, which needs neither
/// configuration nor a release line.
pub fn resolve_repo(cli: &Cli) -> Result<(Gh, Repository)> {
    let gh = Gh::new(cli.repo.clone());
    let repository = repo::repository(&gh)?;
    Ok((gh.scoped_to(&repository.name_with_owner), repository))
}

impl Context {
    /// Match an event branch without falling back to a different release line.
    pub(super) fn for_event(
        cli: &Cli,
        base: &str,
        theme: Theme,
        gh: Gh,
        repository: Repository,
    ) -> Result<Option<Self>> {
        let config = Config::load(&cli.config)?;
        branches::check(&config)?;
        let line = if config.has_branches() {
            match branches::resolve(&config, base) {
                Ok(line) => line,
                Err(branches::BranchError::NoMatch { .. }) => return Ok(None),
                Err(err) => return Err(err.into()),
            }
        } else if base == repository.default_branch.name {
            branches::single(&config, base)?
        } else {
            return Ok(None);
        };
        Ok(Some(Self {
            gh,
            config,
            repository,
            theme,
            root: repo_root(&cli.config),
            line,
            origin: Origin::Ci,
        }))
    }

    /// Resolve configuration, repository and release line.
    pub fn load(cli: &Cli, base: Option<&str>, theme: Theme) -> Result<Self> {
        let config = Config::load(&cli.config)?;
        branches::check(&config)?;
        let (gh, repository) = resolve_repo(cli)?;
        let root = repo_root(&cli.config);

        let (line, origin) = resolve_line(&config, &repository, base, &root)?;

        Ok(Self {
            gh,
            config,
            repository,
            theme,
            root,
            line,
            origin,
        })
    }

    /// Resolve a configured workflow name to an id/slug pair.
    ///
    /// Falls back to the configured string when the workflow is not on
    /// disk — `gh` may still resolve it by display name, and failing here
    /// would be worse than letting GitHub answer.
    pub fn workflow(&self, configured: &str) -> WorkflowRef {
        let available = workflow::discover(&self.root);
        workflow::find(&available, configured)
            .map(|w| w.to_ref())
            .unwrap_or_else(|| WorkflowRef::unresolved(configured))
    }

    /// The branch the Release PR targets.
    pub fn base_branch(&self) -> &str {
        &self.line.base
    }

    /// The branch the release is staged on.
    pub fn release_branch(&self) -> &str {
        &self.line.release
    }

    /// The resolved release line.
    pub fn line(&self) -> &Line {
        &self.line
    }

    /// How the base branch was arrived at, for reporting.
    pub fn base_origin(&self) -> Origin {
        self.origin
    }

    pub fn repo_slug(&self) -> &str {
        &self.repository.name_with_owner
    }
}

/// Resolve the release line this invocation works on.
///
/// The two arms are deliberately different. With `branches` configured
/// the base branch is an *input* that selects a line, so it is detected;
/// without it the base branch is a *setting* with one possible value,
/// and running detection there would silently retarget the Release PR
/// whenever someone happened to be on a feature branch. `--base` still
/// wins in both, because an explicit answer always beats a guess.
fn resolve_line(
    config: &Config,
    repository: &Repository,
    base: Option<&str>,
    root: &std::path::Path,
) -> Result<(Line, Origin)> {
    if !config.has_branches() {
        let (branch, origin) = match base.map(str::trim).filter(|b| !b.is_empty()) {
            Some(b) => (b.to_string(), Origin::Flag),
            None => (repository.default_branch.name.clone(), Origin::Default),
        };
        return Ok((branches::single(config, &branch)?, origin));
    }

    // Nothing detected is not fatal: falling back to the default branch
    // makes `--repo`-only invocations work on the main line, and when it
    // is wrong `resolve` says which branch it assumed and which lines
    // exist — a better error than "could not detect a branch".
    let detected = detect::base_branch(base, root).unwrap_or(Detected {
        branch: repository.default_branch.name.clone(),
        origin: Origin::Default,
    });

    Ok((
        branches::resolve(config, &detected.branch)?,
        detected.origin,
    ))
}

/// Dispatch a workflow, wait for it, and return the validated artifact.
///
/// This is the heart of gh-ship, and the part with the most ways to go
/// wrong. Each step reports before it blocks, because a command that
/// silently waits ten minutes is indistinguishable from one that hung.
pub fn run_workflow(
    ctx: &Context,
    workflow_name: &str,
    branch: &str,
    inputs: &[(&str, String)],
) -> Result<Artifact> {
    let resolved = ctx.workflow(workflow_name);
    let finished = dispatch_and_wait(ctx, &resolved, branch, inputs)?;
    fetch_artifact(ctx, &finished)
}

/// Dispatch a workflow on a ref, find the run it created, and wait for it.
///
/// Every dispatch gh-ship makes goes through here, so a publish that
/// cross-compiles for an hour reports itself exactly like a prepare that
/// takes twenty seconds.
///
/// The run ids on the ref are snapshotted *before* dispatching: that snapshot
/// is what tells the run we caused from the ones that were already there.
pub(crate) fn dispatch_and_wait(
    ctx: &Context,
    workflow: &WorkflowRef,
    branch: &str,
    inputs: &[(&str, String)],
) -> Result<Run> {
    let found = dispatch_and_find(ctx, workflow, branch, inputs)?;
    // No retries: re-running a prepare would push its commit again on a staging
    // branch that already carries the one from the failed attempt.
    wait_for_run(ctx, workflow, &found, Retries::default())
}

/// Dispatch a workflow on a ref and find the run it created, without waiting
/// for that run to finish.
pub(crate) fn dispatch_and_find(
    ctx: &Context,
    workflow: &WorkflowRef,
    branch: &str,
    inputs: &[(&str, String)],
) -> Result<Run> {
    let theme = ctx.theme;

    eprintln!(
        "{}",
        logger::action(theme, "dispatching", &format!("{workflow} on {branch}"))
    );

    let known = run::snapshot(&ctx.gh, workflow, branch);
    if run::dispatch(&ctx.gh, workflow, branch, inputs)? {
        warn_legacy_ship_id(ctx, workflow);
    }

    let found = find_run(ctx, workflow, branch, &known)?;
    eprintln!("{}", logger::detail_url(theme, "run", &found.url));
    Ok(found)
}

/// Tell the user their workflow is running on a compatibility shim.
pub(crate) fn warn_legacy_ship_id(ctx: &Context, workflow: &WorkflowRef) {
    eprintln!(
        "{}",
        logger::skip(
            ctx.theme,
            &format!(
                "`{workflow}` still requires a `ship_id` input; gh-ship supplied a placeholder. \
                 Remove the input and the `ship:` marker from `run-name` — they are no longer \
                 used, and this compatibility shim goes away next release."
            )
        )
    );
}

pub(crate) fn find_run(
    ctx: &Context,
    workflow: &WorkflowRef,
    branch: &str,
    known: &HashSet<u64>,
) -> Result<Run> {
    let theme = ctx.theme;
    let mut announced = false;
    let found = run::find_new(
        &ctx.gh,
        workflow,
        branch,
        known,
        run::appear_timeout(),
        |elapsed| {
            if !announced {
                eprintln!("{}", logger::skip(theme, "waiting for the run to appear"));
                announced = true;
            } else if elapsed.as_secs().is_multiple_of(15) {
                eprintln!(
                    "{}",
                    logger::skip(
                        theme,
                        &format!("still waiting ({})", logger::duration(elapsed))
                    )
                );
            }
        },
    )?;
    Ok(found)
}

/// How many times a failed run may be re-run. The default is never.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Retries {
    /// Re-runs of the failed jobs only.
    pub failed_jobs: u32,
    /// Re-runs of the entire workflow.
    pub full: u32,
}

/// Wait for a run to succeed, re-running it while `retries` allows.
///
/// The failed jobs are re-run first, since that keeps the work that succeeded;
/// the entire workflow is re-run only once that was not enough.
pub(crate) fn wait_for_run(
    ctx: &Context,
    workflow: &WorkflowRef,
    found: &Run,
    retries: Retries,
) -> Result<Run> {
    let theme = ctx.theme;
    eprintln!(
        "{}",
        logger::action(theme, "waiting for", &workflow.to_string())
    );

    let timeout = run::run_timeout();
    // With built-in App authentication the token is replaced before it
    // expires, so the lifetime is no ceiling and there is nothing to warn of.
    if !ctx.gh.uses_app_auth()
        && run::outlives_app_token(timeout)
        && std::env::var("GITHUB_ACTIONS").as_deref() == Ok("true")
    {
        eprintln!(
            "{}",
            logger::warn(
                theme,
                &format!(
                    "SHIP_RUN_TIMEOUT is {}m, at or above the 60m lifetime of a GitHub App \
                     installation token; lower it, and the job's `timeout-minutes`, below 60, \
                     or let gh-ship mint its own token with SHIP_APP_CLIENT_ID and \
                     SHIP_APP_PRIVATE_KEY. A timeout exits with code 75, so the job can be \
                     retried with a fresh token",
                    timeout.as_secs() / 60
                )
            )
        );
    }

    let deadline = Deadline::after(timeout);
    let mut current = found.clone();
    let mut retried = 0;
    loop {
        let finished = wait_until_finished(ctx, workflow, &current, deadline)?;
        if finished.succeeded() {
            eprintln!("{}", logger::ok(theme, &format!("{workflow} succeeded")));
            return Ok(finished);
        }

        let failure = finished.failure(workflow);
        if !finished.is_retryable() || retried >= retries.failed_jobs.saturating_add(retries.full) {
            return Err(failure.into());
        }

        let failed_only = retried < retries.failed_jobs;
        let progress = if failed_only {
            format!("failed jobs ({}/{})", retried + 1, retries.failed_jobs)
        } else {
            let attempt = retried - retries.failed_jobs + 1;
            format!("entire workflow ({attempt}/{})", retries.full)
        };
        eprintln!("{}", logger::warn(theme, &failure.to_string()));
        eprintln!("{}", logger::action(theme, "retrying", &progress));

        if let Err(err) = run::rerun(&ctx.gh, &finished, failed_only) {
            // The publish failure is what the user has to fix. Raising this
            // error instead would hide it, along with the link to the run.
            eprintln!(
                "{}",
                logger::warn(theme, &format!("could not re-run `{workflow}`: {err}"))
            );
            return Err(failure.into());
        }
        current = run::find_attempt(&ctx.gh, workflow, &finished, run::appear_timeout())?;
        retried += 1;
    }
}

/// Wait for one attempt of a run to finish, reporting its progress.
fn wait_until_finished(
    ctx: &Context,
    workflow: &WorkflowRef,
    run: &Run,
    deadline: Deadline,
) -> Result<Run> {
    let theme = ctx.theme;
    let mut last_status = String::new();
    let finished = run::wait(&ctx.gh, workflow, run, deadline, |elapsed, current| {
        // Report on transitions rather than on every poll: a status
        // line per two seconds is noise, a line per state change is
        // information.
        if current.status != last_status {
            last_status = current.status.clone();
            eprintln!("{}", logger::detail(theme, "status", &current.status));
        } else if elapsed.as_secs().is_multiple_of(30) {
            eprintln!(
                "{}",
                logger::skip(
                    theme,
                    &format!("still running ({})", logger::duration(elapsed))
                )
            );
        }
    })?;
    Ok(finished)
}

/// Download and validate the release artifact produced by a run.
fn fetch_artifact(ctx: &Context, finished: &Run) -> Result<Artifact> {
    let theme = ctx.theme;
    let dir = tempfile::tempdir().map_err(|source| ArtifactFetchError::Tempdir { source })?;

    eprintln!("{}", logger::action(theme, "downloading", ARTIFACT_NAME));

    run::download_artifact(&ctx.gh, finished.id, ARTIFACT_NAME, dir.path()).map_err(|e| {
        ArtifactFetchError::Download {
            message: e.to_string(),
            help: format!(
                "the run succeeded but produced no `{ARTIFACT_NAME}` artifact. A conforming \
                 workflow must upload `{ARTIFACT_FILE}` under that name — see {}. Run: {}",
                "https://noirbizarre.github.io/gh-ship/specifications/release-artifact/",
                finished.url
            ),
        }
    })?;

    let path = dir.path().join(ARTIFACT_FILE);
    if !path.exists() {
        return Err(ArtifactFetchError::MissingFile {
            help: format!(
                "the `{ARTIFACT_NAME}` artifact does not contain `{ARTIFACT_FILE}`. \
                 The filename is part of the protocol. Run: {}",
                finished.url
            ),
        }
        .into());
    }

    // Report the artifact under its protocol name rather than the
    // temporary path it happens to occupy: the user never chose that
    // path and it means nothing to them.
    let text =
        std::fs::read_to_string(&path).map_err(|source| ArtifactFetchError::Read { source })?;
    let artifact = validate::validate_str(ARTIFACT_FILE, &text)?;
    eprintln!("{}", logger::ok(theme, "artifact is valid"));
    Ok(artifact)
}

/// Report the `changed: false` outcome.
///
/// A workflow finding nothing to release is the system working. It gets
/// a success marker and exit 0, never a warning.
pub fn report_nothing_to_release(theme: Theme) {
    eprintln!();
    eprintln!("{}", logger::nothing_to_release(theme));
}

/// Print a rendered Release PR for human review.
pub fn print_rendered(theme: Theme, title: &str, body: &str, labels: &[String]) {
    eprintln!();
    eprintln!("{}", logger::rule(theme, "Pull Request"));
    eprintln!();
    eprintln!("{}", logger::detail(theme, "title", title));
    if !labels.is_empty() {
        eprintln!("{}", logger::detail(theme, "labels", &labels.join(", ")));
    }
    eprintln!();
    println!("{body}");
    eprintln!();
    eprintln!("{}", logger::rule(theme, "end"));
}

/// Stdout could not take the `--json` payload.
#[derive(Debug, Error, Diagnostic)]
#[error("could not write the JSON output: {0}")]
#[diagnostic(
    code(ship::output::json),
    help("check that the file or program receiving the output is still writable")
)]
struct JsonOutputError(#[source] std::io::Error);

/// Print the payload of a `--json` flag to stdout.
///
/// Indented, and colored when allowed, in a terminal. Compact and always plain
/// when redirected, whatever the color settings say, so it stays safe to parse.
pub fn print_json(value: &impl Serialize) -> Result<()> {
    console_json::write_json_stdout(value)
        .map_err(std::io::Error::other)
        // The writer leaves the last newline to its caller.
        .and_then(|()| writeln!(std::io::stdout()))
        .map_err(|error| JsonOutputError(error).into())
}
