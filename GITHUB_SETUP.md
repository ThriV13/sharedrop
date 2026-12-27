# GitHub and agentic-workflow setup

> **Status (2026-12-27):** the repository is now **public** (v1.1.0 released). The private-start instructions below describe the original setup and are kept for reference.

This guide explains how to publish the prepared ShareDrop source, then clone it into an agentic development workflow. No repository has been created or pushed by the preparation environment.

## 1. Start private

Create the first repository as **private**. The 0.4.0 code is a development draft with unrun native checks, and public links or logs can expose sensitive data. Make it public only after the review and verification checklist below is complete.

Replace the example owner and repository names with your own. The commands below use `sharedrop` as the repository name and assume a personal GitHub account. For an organization, use `your-organization/sharedrop` where the GitHub CLI accepts an owner-qualified name.

## 2. Preflight the source

From the prepared project root, review the complete file list before initializing Git:

```bash
find . -maxdepth 3 -type f -not -path './.git/*' -not -path './.build/*' -not -path './.venv/*' -not -path './dist/*' | sort
```

After `git init` and `git add .` in the next section, use `git status --short` and `git diff --cached` to review exactly what will be committed.

Confirm that there are no local configuration files, credentials, tokens, private links, logs, virtual environments, build outputs, or private infrastructure details. `.gitignore` helps but does not replace review.

### License decision

The maintainer chose GPL-3.0 on 2026-12-26; the full text is in [LICENSE](LICENSE). Changing the license remains the maintainer's decision — GitHub's [Choose a License](https://choosealicense.com/) guide can help compare options. If the repository is ever kept private and proprietary, do not imply that visitors have reuse rights.

## 3. Option A: publish with GitHub CLI

Install and authenticate [GitHub CLI](https://cli.github.com/) using your normal account workflow:

```bash
gh auth login
gh auth status
```

Do not print or share the authentication token.

From the prepared project root, initialize Git, review the staged files, and create the initial commit:

```bash
git init
git add .
git status --short
git diff --cached --stat
git diff --cached

git commit -m "Initial ShareDrop development draft"
git branch -M main
```

`git diff --cached` can display sensitive content locally. Review it yourself and do not paste it into a public issue or agent prompt. If Git asks for an author identity, configure your own name and email locally with `git config user.name` and `git config user.email`.

Create a private, empty GitHub repository from the local source and set its remote:

```bash
gh repo create sharedrop --private --source=. --remote=origin
```

Push the initial branch:

```bash
git push -u origin main
```

For an organization-owned repository, use the owner-qualified repository name supported by your GitHub CLI version, for example `your-organization/sharedrop`. Do not use `--public` until the public-release checklist is complete.

Verify the result:

```bash
git remote -v
git status --short
gh repo view --web
```

References: [GitHub CLI `gh repo create` manual](https://cli.github.com/manual/gh_repo_create) and [GitHub's guide for adding locally hosted code](https://docs.github.com/en/migrations/importing-source-code/using-the-command-line-to-import-source-code/adding-locally-hosted-code-to-github).

## 4. Option B: create the repository on the web, then push with Git

1. Open [github.com/new](https://github.com/new).
2. Choose your owner and a repository name such as `sharedrop`.
3. Select **Private**.
4. Do **not** add a README, `.gitignore`, or license on GitHub. The prepared local project already contains its initial files, and an empty remote avoids an unrelated initial-commit conflict.
5. Create the repository and copy its HTTPS URL.

Then run:

```bash
git init
git add .
git status --short
git diff --cached
git commit -m "Initial ShareDrop development draft"
git branch -M main
git remote add origin https://github.com/YOUR_OWNER/sharedrop.git
git push -u origin main
```

Replace `YOUR_OWNER` with your GitHub user or organization name. Authenticate through Git's normal credential manager or browser flow. Do not embed a personal access token in the remote URL or in documentation.

## 5. Optional: make a clean source archive

After the initial commit, create an archive containing tracked files only:

```bash
git archive --format=zip --output=../sharedrop-source.zip HEAD
```

Inspect the archive before sending it to another person or machine. This archive is optional; the Git repository is preferable for an agentic workflow because it preserves history, branches, and pull requests. A separate handoff ZIP is available from the **ShareDrop Source Download** canvas; it contains the prepared files but no Git history.

## 6. Clone into your agentic workflow

On the development machine:

```bash
gh repo clone YOUR_OWNER/sharedrop
cd sharedrop
```

Or use the repository's normal HTTPS/SSH clone URL. Open the project in your coding agent and give it a scoped task such as:

```text
Read AGENTS.md, README.md, docs/DEVELOPMENT.md, docs/PROVIDERS.md,
CONTRIBUTING.md, SECURITY.md, and VERIFICATION.md.

Goal: [one specific feature or fix].
Acceptance criteria: [observable behavior and tests].
Create a branch named agent/[short-task].
Preserve the product invariants and security rules in AGENTS.md.
Do not use real credentials, real uploads, or server-side changes.
Run compilation and the full test suite if native execution is available.
If a check cannot run, report it as unrun rather than claiming success.
Update documentation and VERIFICATION.md when behavior or status changes.
Return changed files, commands run, actual results, and remaining manual checks.
```

`AGENTS.md` uses the open [AGENTS.md format](https://agents.md/) for project-local coding-agent guidance. Agent support varies, so also include the relevant instructions in the session prompt. Explicit user instructions take precedence.

## 7. Use branches and pull requests

For each agent task:

```bash
git switch -c agent/short-task
# Let the agent make and validate the scoped change.
git status --short
git diff
git add .
git commit -m "Describe the scoped change"
git push -u origin agent/short-task
```

Open a pull request with GitHub CLI:

```bash
gh pr create --title "Describe the change" --body "Summary, tests run, and remaining manual checks"
```

Or open the branch on GitHub and use the supplied pull-request template. Review the diff and verification evidence before merging. Do not allow an agent to push, merge, publish a release, or use real provider accounts without explicit authorization.

## 8. Recommended repository settings

After the first push:

- Keep the repository private during development.
- Protect `main` and require a pull request for changes.
- Require the compilation and offscreen test suite once a CI workflow has been added and proven reliable.
- Use the supplied bug-report, feature-request, and pull-request templates.
- Add a license before public open-source distribution.
- Add a private security contact or enable private vulnerability reporting before accepting public security reports.
- Create releases only after the AppImage and real provider checks are complete.

No CI workflow is included in this handoff because it has not been executed or validated here. Add one incrementally rather than claiming a green pipeline that does not exist.

## 9. Public-release checklist

- [ ] Compilation and all automated tests pass from a clean checkout.
- [ ] KDE Plasma, system-font, drag-and-drop, clipboard, and desktop-integration checks pass.
- [ ] Filen and Proton success and failure paths pass with non-sensitive files.
- [ ] The packaged AppImage is built and manually tested on the target architecture.
- [ ] `VERIFICATION.md` records actual evidence and remaining limitations.
- [ ] No credentials, tokens, private links, logs, personal paths, or infrastructure details are tracked.
- [ ] A license and security-contact decision have been made.
- [ ] The repository visibility and release notes match the actual verification status.
