# Configuration

gh-ship is configured by `.github/ship.yml`. Generate it with
[`gh ship init`](cli.md#gh-ship-init), or write it by hand.

Only `version` and `workflows.prepare` are required.

## Editor support

Add the modeline as the first line and your editor will offer completion and
flag mistakes as you type. `gh ship init` writes it for you.

```yaml
# $schema: https://noirbizarre.github.io/gh-ship/schema/config/v1.json
```

It is a comment, so it costs nothing at parse time and older gh-ship versions
ignore it. This `$schema:` form is understood by both yaml-language-server
(VS Code, Neovim) and JetBrains IDEs. The schema is for your editor;
`gh ship validate` keeps its own checks, which explain problems in more detail
than a schema error can.

## Minimal

```yaml
# $schema: https://noirbizarre.github.io/gh-ship/schema/config/v1.json
version: 1
workflows:
  prepare: prepare-release
```

## Complete

```yaml
# $schema: https://noirbizarre.github.io/gh-ship/schema/config/v1.json
version: 1

# Branch on which the release is staged. gh-ship stages each release on a
# throwaway branch and moves this one onto the result, so do not push to it
# yourself — anything else pushed there is discarded.
release_branch: release/next

# The branches gh-ship releases from, one release line each.
# Omit it and the repository's default branch is the only line.
branches: [main]

workflows:
  prepare: prepare-release
  publish: publish-release

pull_request:
  title: "chore(release): {{ version }}"
  header: |
    This PR prepares the next release.
  footer: |
    Generated automatically by gh-ship.
  labels: [release]
  reuse: true

release:
  draft: true
  publish_input: tag
  retry_failed_jobs: 0
  retry: 0
```

## Reference

### Root

| Key | Type | Default | Meaning |
|---|---|---|---|
| `version` | integer | — | **Required.** Config schema version. Must be `1`. |
| `release_branch` | template | `release/next` | Branch the release is staged on. |
| `branches` | list | repo default | Base branches to release from, one release line each — see [Release lines](#release-lines). Entries are branch names, or mappings with `branch` and an optional `release_branch`. |
| `workflows` | object | — | **Required.** See below. |
| `pull_request` | object | [see below](#pull_request) | Release PR rendering. Every key defaults. |
| `release` | object | [see below](#release) | GitHub Release behaviour. Every key defaults. |

### `workflows`

| Key | Type | Meaning |
|---|---|---|
| `prepare` | string | **Required.** Workflow that produces the release artifact. |
| `publish` | string | Optional. Workflow that builds and uploads assets. |

Values are the workflow's **filename without the extension** — its slug:

```
.github/workflows/prepare-release.yml    ->   prepare-release
.github/workflows/prepare-release.yaml   ->   prepare-release
```

Either extension is discovered, and both yield the same slug.

The `name:` inside the workflow is display only, so it is free to carry emoji
(`🚀 Prepare Release`) and can be changed without touching this file. A full
filename or a display name is still accepted, but the slug is the stable identity
and what `gh ship init` writes.

!!! warning "These must be dispatchable"

    A workflow named here **must** declare `on: workflow_dispatch`. A
    `workflow_call`-only workflow cannot be started through the API at all.
    See [Workflows](workflows.md).

## Release lines

Most projects release from one branch. Some need more: a `1.x` line kept alive
for security fixes while `main` moves on to `2.0`. `branches` lists the base
branches gh-ship releases from, and `release_branch` becomes a template rendered
once per line — so nothing is duplicated.

```yaml
version: 1
branches: [main, "release/*"]
release_branch: "next/{{ branch }}"
workflows:
  prepare: prepare-release
```

That gives two independent releases in flight:

| Base branch | Release branch | Release PR |
|---|---|---|
| `main` | `next/main` | `next/main` → `main` |
| `release/1.x` | `next/release/1.x` | `next/release/1.x` → `release/1.x` |

Each line gets its own release branch, its own Release PR and its own staging
branches, so two prepares can run at once without touching each other.

### Entries

An entry is written either as a **branch name** or as a **mapping**:

```yaml
release_branch: "next/{{ branch }}"
branches:
  - branch: main               # this line deviates
    release_branch: next/release
  - "release/*"                # this one uses the top-level template
```

The two forms mean the same thing when the mapping carries no `release_branch`;
`- main` and `- {branch: main}` are one and the same line. Reach for the mapping
only when a line needs its own release branch — the plain form stays the common
case.

| Key | Meaning |
|---|---|
| `branch` | **Required.** The base branch to release from. A glob if it holds `*`. |
| `release_branch` | This line's template, overriding the top-level one. |

An entry containing `*` is a **glob**; anything else is an **exact branch
name**. A glob may contain at most one `*`, and `*` matches `/` — so
`release/*` covers `release/1.x` as well as `release/1/x`.

Exact entries are matched first, whatever their order in the file, then globs in
the order they are written, first match winning. An exact `release/next` entry
therefore takes precedence over `release/*`. Avoid a bare `*` selector: it also
matches every release branch, which the branch-safety checks reject.

A branch matching no entry is refused, rather than released from by accident.

!!! tip "The selector key is `branch`, not `match`"

    `match` is the name of the *template variable* — what a `*` captured. The
    key naming the branch is `branch`. gh-ship says so if you reach for the
    other one.

### The `release_branch` template

`release_branch` is a MiniJinja template with two variables:

| Variable | Meaning |
|---|---|
| `{{ branch }}` | The full base branch name, e.g. `release/1.x`. |
| `{{ match }}` | What the `*` captured, e.g. `1.x`. For an exact entry, the branch itself. |

An entry's own `release_branch` is a template too, with the same context, and
wins over the top-level one for that line.

!!! warning "Two lines must never stage on the same branch"

    They would share a head branch, and so a Release PR, and each prepare would
    silently overwrite the other's. `gh ship validate` refuses four ways of
    getting there:

    - a **glob whose release branch does not vary** with what it matches —
      `branches: ["release/*"]` with a constant `release_branch` would collect
      every maintenance line onto one branch;
    - **two globs that can produce one name** — `release/*` and `v*` under
      `next/{{ match }}` both send `1.x` to `next/1.x`;
    - **two exact lines** rendering to the same name;
    - a **release branch that is also a base branch**, which would open a pull
      request from a branch into itself.

    Keep rendered release names distinct from every base selector and from
    other release lines. `{{ match }}` distinguishes captures within one glob,
    but not necessarily different selectors; using `{{ branch }}` or distinct
    per-line prefixes can distinguish them. Validation probes common collisions;
    it cannot prove arbitrary templates collision-free. Concrete line resolution
    also rejects base-branch targets and collisions with configured exact lines.

### Which branch am I on?

`prepare`, `preview`, `release` and `status` need to know which line they are
working on. They look, in order:

1. `--base <branch>`, or `SHIP_BASE_BRANCH`.
2. The GitHub Actions environment — the branch a PR targets on a
   `pull_request` event, otherwise the branch of the run. A run on a tag names
   no branch, and is not guessed at.
3. The local checkout's current branch, read from `.git/HEAD`.
4. The repository's default branch.

Detection only happens when `branches` is configured. Without it there is one
line and nothing to select, so the repository default branch is used exactly as
before — being on a feature branch never retargets your Release PR.

`gh ship status` reports which it used:

```
base branch: release/1.x (detected from CI)
release line: release/*
```

### Migrating from `base_branch`

`base_branch` was replaced by `branches`, which is the same idea at any arity:

```yaml
# before
base_branch: develop

# after
branches: [develop]
```

### `pull_request`

| Key | Type | Default | Meaning |
|---|---|---|---|
| `title` | template | `chore(release): {{ version }}` | PR title — and the squash commit subject. |
| `header` | template | — | Markdown prepended to the release notes. |
| `footer` | template | — | Markdown appended after the release notes. |
| `labels` | list | `[]` | Labels added to the Release PR. Updates preserve existing labels, including ones removed from configuration. |
| `reuse` | boolean | `true` | Reuse the existing Release PR instead of opening a new one each time. |

### The PR title is the release commit message

When the Release PR is squash-merged, GitHub composes the commit from the PR
title and appends `(#42)`. The default title is therefore a Conventional Commit:

```
chore(release): 1.4.0 (#42)
```

That subject is parseable by the same tooling your prepare workflow already runs
(git-cliff, commitlint, semantic-release), and the `(#42)` GitHub appends is the
link back to the pull request — so no commit body is needed.

If you want GitHub to use the PR title verbatim, two repository settings control
it:

```console
$ gh api -X PATCH repos/OWNER/REPO \
    -f squash_merge_commit_title=PR_TITLE \
    -f squash_merge_commit_message=BLANK
```

Without `PR_TITLE`, GitHub prefers the bump commit's own subject whenever the PR
has a single commit — which a Release PR usually does — and `pull_request.title`
is silently bypassed. Without `BLANK`, the entire PR body is copied into git
history: the full release notes *and* the embedded `<!-- ship:artifact -->`
JSON that gh-ship uses to carry its state.

!!! warning "Your changelog tool must ignore the release commit"

    A Conventional release commit is one your changelog tool will *parse* — so
    it must also be told to skip it. Otherwise `chore(release): 1.4.0 (#42)`
    shows up in the next changelog under "Chores", and, worse, counts as an
    unreleased change: the next prepare then sees something to release and
    proposes `1.4.1` out of nothing, every time, forever.

    The scaffolded workflow already commits the version bump as
    `chore(release): <version>`, so this rule is one you need regardless of how
    the Release PR is merged.

    For [git-cliff](https://git-cliff.org), in `cliff.toml`:

    ```toml
    [git]
    commit_parsers = [
      { message = "^chore\\(release\\):", skip = true },
      # …
    ]
    ```

    For [semantic-release](https://semantic-release.gitbook.io) and
    [Commitizen](https://commitizen-tools.github.io/commitizen/), `chore` is
    already a non-releasing type by default.

### Reusing the Release PR

By default a release keeps one pull request for its whole life, so its number,
its comments and its review state survive repeated prepares. A closed but
unmerged Release PR is reopened rather than replaced; a merged one is left alone
and a new PR is opened, because that release has shipped.

```yaml
pull_request:
  reuse: false   # close the open Release PR and open a fresh one each prepare
```

The body is assembled as:

```
{{ header }}

{{ release notes from your workflow }}

{{ footer }}
```

Parts that are absent or empty are omitted, with no stray blank lines.

### `release`

| Key | Type | Default | Meaning |
|---|---|---|---|
| `draft` | boolean | `true` | Create the release as a draft, then publish it after the publish workflow succeeds. |
| `publish_input` | `tag` or `ref` | `tag` | Publisher input contract: send `tag=<tag>` or `ref=refs/tags/<tag>`. Workflow execution stays on the release tag in both modes. |
| `retry_failed_jobs` | integer | `0` | How many times to re-run only the failed jobs when the publish workflow fails. See [Retrying a failed publish](#retrying-a-failed-publish). |
| `retry` | integer | `0` | How many times to re-run the entire publish workflow when it fails. |

Use `release.publish_input: ref` to opt into a ref-based publisher. The selected
input must be declared under `workflow_dispatch.inputs`; gh-ship sends only that
input, even if the workflow declares both. It never infers the mode from workflow
inputs. Existing tag-based publishers need no changes. See the
[ref-based publisher example](workflows.md#opting-into-ref-inputs).

!!! tip "Leave `draft` alone unless you have a reason"

    Creating the release visible-first notifies every watcher of a release with no
    assets attached. Draft-first is the only ordering where a release becomes
    visible complete.

### Retrying a failed publish

By default, `gh ship release` stops when the publish workflow fails, and the
release stays a draft. Set `retry_failed_jobs`, `retry` or both to re-run the
workflow first:

```yaml
release:
  retry_failed_jobs: 2
  retry: 1
```

1. The failed jobs, and the jobs that depend on them, are re-run up to
   `retry_failed_jobs` times. Jobs that succeeded are kept.
2. If the run still fails, the entire workflow is re-run up to `retry` times.

With the values above, the publish workflow runs at most four times. Both
settings re-run the same workflow run, on the same tag and commit.

- Only the `failure` and `timed_out` conclusions are retried. A cancelled run is not.
- All attempts share one [`SHIP_RUN_TIMEOUT`](cli.md#waiting). If it expires during a retry, the command exits with [code `75`](cli.md#exit-codes).
- Each `gh ship release` command starts with the full number of retries.
- Nothing is retried with `--no-wait`, because the command returns before the result is known.
- The prepare workflow is never retried.

!!! warning "The publish workflow must be safe to run twice"

    A retry can upload assets that the failed attempt already attached to the
    release. Use `gh release upload --clobber`, as the workflow generated by `gh
    ship init` does, so that they are replaced. Without `--clobber`, the upload
    fails.

## Templates

Templates are [MiniJinja](https://docs.rs/minijinja) (Jinja2-compatible).

**The release artifact is the root context.** The vocabulary is exactly what the
[artifact specification](specifications/release-artifact.md) documents:

| Expression | Value |
|---|---|
| `{{ version }}` | `1.4.0` |
| `{{ tag }}` | `v1.4.0` |
| `{{ changed }}` | `true` |
| `{{ release.name }}` | `Release v1.4.0` |
| `{{ release.notes }}` | the changelog your workflow produced |
| `{{ release.prerelease }}` | `false` |

!!! danger "Not `{{ release.version }}`"

    `version` and `tag` are at the **root**, not under `release`. `release` holds
    only the GitHub Release fields.

Examples:

```yaml
pull_request:
  title: "chore(release): {{ version }}"
  header: |
    Shipping `{{ tag }}`.
    {% if release.prerelease %}
    :warning: This is a pre-release.
    {% endif %}
```

!!! warning "`release_branch` is the exception"

    The `pull_request` templates above describe a release, so the artifact is
    their context. `release_branch` names a branch, and is rendered before any
    workflow has run — there is no artifact yet. Its context is the branch:
    `{{ branch }}` and `{{ match }}`, and nothing else. See
    [Release lines](#the-release_branch-template).

## Overrides from the artifact

A workflow can override rendering per release by setting `pull_request` in the
artifact. Artifact values win over config:

```json
{
  "schemaVersion": 1,
  "changed": true,
  "version": "2.0.0",
  "tag": "v2.0.0",
  "pull_request": {
    "title": "Release 2.0.0 — breaking changes",
    "labels": ["breaking"]
  }
}
```

Setting `pull_request.body` in the artifact replaces the body entirely, skipping
header/footer assembly.

Labels from both sources are merged, without duplicates.
