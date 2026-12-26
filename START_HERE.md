# FilenDrop 0.4.0 source handoff

This package contains the FilenDrop development draft: application source, tests, packaging files, and the GitHub/agent documentation. It is intended for review and further work in Vibe Code, not for use as a verified release.

## Open the project in Vibe Code

1. Extract `filen-drop-0.4.0-source.zip` on your development machine.
2. Open the extracted `filen-drop` directory as a project in Vibe Code.
3. Review `AGENTS.md`, `README.md`, `VERIFICATION.md`, and `SECURITY.md` before asking the agent to change anything.
4. Give the agent one scoped task at a time. Use a branch such as `agent/short-task`, review the diff, and use a pull request when a GitHub repository is available.

Suggested first prompt:

```text
Read START_HERE.md, AGENTS.md, README.md, docs/DEVELOPMENT.md,
docs/PROVIDERS.md, CONTRIBUTING.md, SECURITY.md, and VERIFICATION.md.

Inspect this FilenDrop 0.4.0 development draft and report the project structure,
the implemented provider flow, and the validation gaps. Do not change files yet.
Do not use real credentials, real uploads, private links, or server-side services.
If native execution is available, run the documented compilation and tests and
report the exact commands and results. Otherwise mark every unrun check clearly.
Wait for my scoped task before editing.
```

## Validation on your machine

From the extracted project root, with Python and the required dependencies available:

```bash
python3 -m venv .venv
. .venv/bin/activate
python -m pip install -r requirements.txt
python -m compileall -q src tests run_filen_drop.py
QT_QPA_PLATFORM=offscreen PYTHONPATH=src python -m unittest discover -s tests -v
```

The source ZIP check performed during handoff only verifies the archive structure and embedded file bytes. It does not establish Python syntax, Qt compatibility, GUI behavior, provider behavior, or AppImage integrity. See `VERIFICATION.md` for the full manual matrix.

To build an AppImage on an authorized Linux machine with network access:

```bash
bash build-appimage.sh
```

## Safety and release status

- Keep the work local and private until you explicitly approve a GitHub push.
- Never commit passwords, tokens, credential-bearing configuration, environment dumps, private links, logs, or private infrastructure details.
- Use non-sensitive test files and leave the existing server-side Filen setup untouched.
- No license has been selected. Choose one before public open-source distribution.
- No CI workflow is included because none has been validated here.
- No GitHub repository was created or pushed during preparation.
