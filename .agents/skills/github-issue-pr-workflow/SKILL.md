---
name: github-issue-pr-workflow
description: >-
  Standardizes StayActive's end-to-end GitHub Issue and Pull Request workflow.
  Use when the user asks to pick up, implement, fix, review, or close a GitHub
  Issue, create or update a feature/fix branch, run pre-PR checks, open or
  update a PR, monitor CI checks, or merge a PR and clean up branches.
---

# GitHub Issue & PR Workflow (StayActive)

Follow this standardized loop for all Issue-driven development and Pull Requests in `GavinWu1991/StayActive`.

## Rules & Guardrails

- **Never commit or push directly to `main`.** Always work on a dedicated branch.
- **One Issue, one focused PR** unless the user explicitly asks to batch related Issues.
- **Never skip or bypass CI.** The required check on `main` is `PR Quality Gate / quality-gate`.
- **Do not merge without user approval** (unless the user explicitly asked to merge in the current request) and a green required check.
- **Use `gh` CLI safely:** pass multi-line bodies via `--body-file` (or a heredoc/temp file) to avoid shell-quoting bugs. Check `gh auth status` if a command fails with auth errors.
- Reusable Issue and PR body templates live in [templates.md](./references/templates.md).

## Workflow Steps

### 1. Intake or Create the Issue

- **If starting from an existing Issue:**
  ```bash
  gh issue view <number> --comments
  ```
  Confirm scope, acceptance criteria, labels, and whether any related PR already exists (`gh pr list --search "<number>"`).
- **If creating a new Issue first:**
  Use existing labels (`bug`, `enhancement`, `documentation`, etc.) and follow the templates in [templates.md](./references/templates.md):
  ```bash
  gh issue create --title "<concise title>" --label "<label>" --body-file <body.md>
  ```
  Keep titles crisp and include phase/priority, context, proposed approach, and checkable acceptance criteria.

### 2. Sync `main` and Create a Branch

Ensure a clean working tree (`git status`), update `main`, and branch off it:

```bash
git checkout main && git pull --ff-only origin main
git checkout -b <type>/<issue-number>-<short-slug>
```

Branch naming convention (consistent with repo history):
- `feat/<num>-<slug>` — new features / enhancements
- `fix/<num>-<slug>` — bug fixes
- `docs/<num>-<slug>` — documentation only
- `chore/<num>-<slug>` — refactoring, CI, dependencies, tooling

(If there is no Issue number for a tiny chore, omit `<num>-`.)

### 3. Implement with StayActive Conventions

- Keep changes minimal and strictly scoped to the Issue's acceptance criteria.
- **Rust backend (`src-tauri/src/`):** add/update focused unit tests (`#[cfg(test)]`) covering new logic and edge cases.
- **UI copy (`src/`):** whenever user-facing strings change, update **both** `src/locales/en.json` and `src/locales/zh.json`.
- **Settings changes:** preserve backward compatibility for older `settings.json` files using `#[serde(default = ...)]` and add deserialization/validation tests in `src-tauri/src/settings.rs`.
- **CI/workflow changes (`.github/workflows/**`, `scripts/ci/**`):** run the relevant contract tests under `tests/ci/*.test.sh`.

### 4. Run Local Quality Gate (Before Push / PR)

Run the exact checks executed by GitHub Actions:

```bash
bash scripts/ci/commands.sh quality-gate
```

*(Note: `quality-gate` runs `npm ci`, `npm run build`, `cargo test --manifest-path src-tauri/Cargo.toml`, and `cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings`. If you only want to skip `npm ci` during tight iteration, run `npm run build && cargo test --manifest-path src-tauri/Cargo.toml && cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings`, then verify cleanly before opening the PR.)*

Do not open or mark a PR ready if build, tests, or clippy (`-D warnings`) fail.

### 5. Commit and Push

Review the diff (`git status && git diff --stat`), commit cleanly with a concise message referencing the Issue, and push:

```bash
git add <intended-files>
git commit -m "<type>: <concise summary> (#<issue-number>)"
git push -u origin HEAD
```

Avoid staging unrelated build artifacts or local IDE files.

### 6. Open (or Update) the Pull Request

Draft the PR body using the template in [templates.md](./references/templates.md). Make sure it contains:
- `Closes #<issue-number>` (or `Fixes #<issue-number>`) so GitHub links and auto-closes the Issue on merge.
- Summary of changes and exact local verification results.
- Any manual verification still needed (e.g., macOS Accessibility permission, tray UI, multi-monitor behavior).

Create the PR targeting `main`:

```bash
gh pr create --base main --head <branch> --title "<type>: <concise title>" --body-file <pr-body.md>
```

Use `--draft` if the work is incomplete or awaits design feedback.

### 7. Monitor CI & Address Review Feedback

Check the required status check (`PR Quality Gate / quality-gate`):

```bash
gh pr checks <pr-number> --watch
```

If CI fails or reviewers request changes:
1. Inspect failure logs: `gh run view <run-id> --log-failed`
2. Fix on the **same branch**, re-run the relevant local checks, commit, and push.
3. Wait for `PR Quality Gate / quality-gate` to turn green again.

### 8. Merge & Post-Merge Cleanup

Only after `PR Quality Gate / quality-gate` passes and the user confirms merging:

```bash
gh pr merge <pr-number> --squash --delete-branch
git checkout main && git pull --ff-only origin main
```

Verify completion:
- `gh pr view <pr-number> --json state,mergedAt` shows `MERGED`.
- `gh issue view <issue-number> --json state` shows `CLOSED` (close manually only if GitHub did not auto-close it).
- Report the merged PR URL, closed Issue URL, and any follow-up Issues/notes.

### Release Reminder

Merging to `main` triggers `Main Release Pipeline` (build & artifacts only — it does **not** publish a public GitHub Release). Public releases are cut separately by bumping `src-tauri/tauri.conf.json` `version`, merging to `main`, and pushing a matching `vX.Y.Z` tag. See [docs/ci/github-actions-pipeline.md](../../../docs/ci/github-actions-pipeline.md).

## Completion Checklist

- [ ] Issue created or reviewed with clear acceptance criteria
- [ ] Branch created from up-to-date `main` following `<type>/<num>-<slug>`
- [ ] Local quality gate passed (`npm run build`, `cargo test`, `cargo clippy -- -D warnings`)
- [ ] PR opened against `main` with `Closes #<num>` and verification summary
- [ ] Required check `PR Quality Gate / quality-gate` passed
- [ ] After merge (when requested): branch deleted, `main` synced, Issue confirmed closed
