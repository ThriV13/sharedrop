## Summary

Describe the change and why it is needed.

## Scope

- Provider: Filen.io / Proton Drive / both / not provider-specific
- Configuration or compatibility impact:
- Documentation updated:

## Automated validation

List the exact commands and actual results. If a command was not run, say so and explain why.

```text
python -m compileall -q src tests run_filen_drop.py
QT_QPA_PLATFORM=offscreen PYTHONPATH=src python -m unittest discover -s tests -v
```

## Manual validation

List the KDE, desktop-integration, and non-sensitive provider checks performed. Offscreen tests alone are not proof of Plasma or real provider behavior.

## Security review

- [ ] No credentials, tokens, private links, logs, or environment dumps are included.
- [ ] No private infrastructure or unnecessary personal paths are included.
- [ ] CLI calls use argument arrays without a shell.
- [ ] Public-sharing confirmation and failed-upload short-circuiting are preserved.
- [ ] Test fixtures use dummy data only.

## Remaining work

List unrun checks, known limitations, and follow-up issues. Do not claim packaging or real provider verification without evidence.
