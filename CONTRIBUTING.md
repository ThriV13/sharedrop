# Contributing to FilenDrop

Thank you for considering a contribution. FilenDrop 0.4.0 is currently a development draft, so please include verification status with every change and avoid presenting unrun checks as passing.

## Before you start

Read:

- `AGENTS.md` for product invariants and agent instructions.
- `README.md` for user-facing behavior.
- `docs/DEVELOPMENT.md` for setup and architecture.
- `docs/PROVIDERS.md` for Filen and Proton command contracts.
- `SECURITY.md` before handling logs, configuration, or provider tests.
- `VERIFICATION.md` for existing validation gaps.

For a substantial change, open an issue first and describe the user-visible problem, the affected provider, and the proposed acceptance criteria.

## Development setup

From the repository root:

```bash
python3 -m venv .venv
. .venv/bin/activate
python -m pip install -r requirements.txt
```

Create a focused branch:

```bash
git switch -c your-name/short-description
```

Use a branch name such as `agent/proton-conflict-test` or `fix/settings-migration`. Do not commit directly to a protected main branch when a pull request is expected.

## Code guidelines

- Target Python 3.10 or newer and PySide6-Essentials `>=6.8,<7`.
- Keep provider-independent logic in `core.py` and Qt behavior in `app.py` where practical.
- Use argument arrays for every CLI invocation. Never introduce `shell=True` or a concatenated shell command.
- Preserve the existing Filen command order and configuration compatibility unless a documented migration is requested.
- Keep provider settings independent and validate provider-specific remote paths.
- Perform blocking CLI work outside the GUI thread and communicate through Qt signals.
- Do not force a Qt style, palette, stylesheet, font family, or font size.
- Preserve one-file selection, review, explicit public-sharing confirmation, remote-only name editing, and failed-upload short-circuiting.
- Add focused tests for changed behavior. Use mocked runners and temporary files rather than real accounts.
- Do not add a formatter, linter, or dependency solely as part of an unrelated fix. No formatter or linter is currently configured by this draft.

## Validation

Run the following when native execution is available:

```bash
python -m compileall -q src tests run_filen_drop.py
QT_QPA_PLATFORM=offscreen PYTHONPATH=src python -m unittest discover -s tests -v
```

For an AppImage change, run this on the target Linux machine with network access:

```bash
bash build-appimage.sh
```

Also perform the relevant manual checks from `docs/DEVELOPMENT.md` and `VERIFICATION.md`. Offscreen tests do not establish Plasma styling, system-font behavior, native drag-and-drop, clipboard integration, or real provider behavior.

If you cannot run a check, say so explicitly in the pull request. Include the exact command and the reason it was not run. Do not claim a real upload, link creation, or package build without evidence.

## Documentation

Update documentation when behavior, configuration, commands, or validation status changes:

- `README.md` for user-facing changes.
- `docs/PROVIDERS.md` for CLI or provider semantics.
- `docs/DEVELOPMENT.md` for architecture or workflow changes.
- `AGENTS.md` for new agent-relevant invariants or commands.
- `VERIFICATION.md` for new evidence or remaining gaps.

Keep private paths, account details, tokens, and infrastructure information out of public documentation.

## Pull requests

Use the supplied pull-request template. Include:

1. A concise summary and the reason for the change.
2. The affected provider and configuration keys.
3. Tests added or updated.
4. Exact commands run and their actual results.
5. Manual checks performed and checks still required.
6. A security review confirming that no credentials, tokens, private logs, or sensitive files are included.

Example commit subjects:

```text
Add Proton conflict-strategy tests
Fix legacy video-folder migration
Document provider verification limits
```

Keep commits focused and describe why the change is needed when the subject alone is insufficient.

## License

No license has been selected for this handoff. The maintainer must choose and add one before making the repository public as open source. Contributions should not assume a license that the repository does not contain.
