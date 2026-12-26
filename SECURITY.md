# Security and privacy

ShareDrop uploads local files and creates public links. Treat the application, its logs, its configuration, and its test data as security-sensitive even though the application does not intentionally store account passwords or session tokens.

## Current status

This is a development draft. Do not use it for sensitive files until the provider flows, failure handling, packaging, and desktop behavior have been verified on the target machine.

## Reporting a vulnerability

Do not open a public issue containing credentials, tokens, private links, configuration files, environment dumps, or sensitive uploads.

Before public release, the maintainer should enable GitHub private vulnerability reporting where available or publish a private security contact in this file. Until then, use the established private channel through which you obtained the project. Include the affected version, reproduction steps, and potential impact, but redact secrets and personal data.

## Credentials and local configuration

- Authenticate each CLI separately outside ShareDrop.
- Never put a password, API key, session token, or credential-bearing path in source code, tests, issues, pull requests, or agent prompts.
- Do not commit `~/.config/sharedrop/config.json` or the legacy `~/.config/filen-drop/config.json`, CLI configuration, `.env` files, logs, or provider session data.
- `.gitignore` reduces accidental inclusion but is not a security boundary. Review `git status --short` and the staged diff before committing.
- Do not use `git add -f` to bypass an ignore rule for a sensitive file.
- Do not print authentication tokens with CLI commands or include them in debugging output.

The application writes its own settings through a temporary file and attempts to set mode `0600`. Filesystem and packaging behavior still needs target-machine verification.

## Public links

Anyone with a public link may be able to access the shared item, depending on the provider and link settings.

- Review the provider, destination, expiration, and confirmation dialog before uploading.
- Use non-sensitive test files.
- Check existing Proton link password and expiration settings before reusing a remote filename.
- Do not assume that a Proton viewer link prevents downloads.
- Revoke or expire links when they are no longer needed using the provider's controls.

A public URL can itself be sensitive. Share it only with intended recipients.

## Command-line handling

The application uses argument arrays and no shell. This avoids shell interpolation but does not make sensitive arguments safe.

Proton's documentation warns that a password typed on a command line can enter shell history and be visible in the process list. ShareDrop does not supply a Proton link password; do not add one to logs or issue reports.

## Activity logs and errors

Proton success logging uses a reduced summary instead of dumping the full sharing JSON. Filen logging retains CLI output for compatibility, and error messages can include CLI standard output or standard error.

Before sharing an Activity log or error report:

- Remove local paths and filenames that are private.
- Remove public links and any embedded keys.
- Remove account names, tokens, passwords, and credential-bearing configuration.
- Check both standard output and standard error, not only the final exception line.

Automated tests use mocked runners and temporary files. Do not replace them with real authenticated uploads in a shared CI environment.

## Desktop and packaging scope

This project is a desktop application. Development must not start, restart, reconfigure, or clean up server-side Filen or unrelated homelab services. Do not include private server addresses, container configuration, or recovery credentials in the repository.

AppImage builds download dependencies and tools. Run builds only on an authorized machine with network access, and inspect the resulting package before distributing it.

## Security review checklist

Before every commit or release:

- [ ] No credentials, tokens, private links, or environment dumps are tracked.
- [ ] No real provider configuration or Activity log is included.
- [ ] Test fixtures contain only dummy data.
- [ ] CLI calls use argument arrays without a shell.
- [ ] Public-sharing confirmation and failed-upload short-circuiting remain intact.
- [ ] Documentation does not expose private infrastructure or personal paths.
- [ ] The staged diff and `git status --short` have been reviewed.
