# Provider contracts

FilenDrop keeps provider-specific behavior in `src/filen_drop/core.py` and provider-specific widgets in `src/filen_drop/app.py`. This document is the reference for changing or testing those contracts.

The commands below describe the **0.4.0 draft**. They have been checked against the linked documentation, but no live CLI operation has been performed for this revision.

## Common job model

A `ShareJob` contains:

- `source`: the local `Path`.
- `remote`: the full remote file path.
- `expires`: one of `never`, `1h`, `6h`, `1d`, `3d`, `7d`, `14d`, or `30d`.
- `downloadable`: the Filen viewer-download preference.
- `category`: `image`, `video`, or `other`.
- `provider`: `filen` or `proton`.

`build_commands` returns two argument arrays: upload first, public link second. `run_job` executes them in that order and stops if upload fails. No provider command is assembled as a shell string.

## Filen.io

### Commands

```text
filen --no-input upload --resume <source> <remote>
filen --no-input public-link <remote> --expires <value> --no-password <--download|--no-download>
```

The executable is the first array item, so a path containing spaces remains one argument. A leading `~` is expanded without a shell.

### Destinations

| Category | Default remote folder |
| --- | --- |
| Photo | `/Sharing/Photos` |
| Video | `/Sharing/Clips` |
| Other | `/Sharing/Files` |

The full remote path is passed to the Filen CLI. The previous `folder` configuration key remains the video destination for compatibility and is saved alongside `video_folder`.

Missing parent behavior depends on the installed Filen CLI. The app does not add an unverified folder-creation command. A same-name remote file may be replaced, so the confirmation dialog warns before upload.

### Links

The app requests no link password and passes the selected relative expiry to Filen. `--download` or `--no-download` reflects the Filen-only checkbox. The URL extractor accepts the established `https://app.filen.io/#/...` form after removing ANSI color sequences.

Reference: [Filen CLI documentation](https://docs.filen.io/docs/cli-rs/readme/) and [access-files documentation](https://docs.filen.io/docs/cli-rs/access-files/).

## Proton Drive

### Commands

```text
proton-drive filesystem upload --json --skip-thumbnails \
  --folder-conflict-strategy merge \
  --file-conflict-strategy create-new-revision \
  <source> <parent-folder>

proton-drive sharing set-url --json --role viewer \
  [--expiration <ISO-8601-UTC-timestamp>] <remote-file>
```

The official reference checked on 2026-12-26 describes Drive CLI v0.9.0. Check `proton-drive help` and the installed version before assuming another release has the same contract.

### Upload semantics

Unlike Filen, Proton receives a **parent folder**, not a full destination file path. It derives the remote basename from the local source.

If the requested remote basename differs from the resolved source basename, `run_job` creates a temporary hard link with the requested name. If that fails, it tries `shutil.copy2`. The temporary directory is removed after the operation. Direct `build_commands` use with a mismatched basename raises `ValueError` instead of silently uploading the wrong name.

The upload uses:

- `--json` to disable interactive prompts and produce a transfer summary.
- `--skip-thumbnails` to avoid thumbnail-generation failures preventing an upload.
- `--folder-conflict-strategy merge` for folder conflicts.
- `--file-conflict-strategy create-new-revision` for differing same-name files.

Proton automatically skips a file with the same name and content. After a successful CLI exit, the app still creates or updates the public link. A failed item is expected to produce a nonzero CLI exit; the app stops on that failure.

### Paths

The app accepts destinations under:

- `/my-files`
- `/devices`
- `/shared-with-me`

Default category folders are:

| Category | Default remote folder |
| --- | --- |
| Photo | `/my-files/Sharing/Photos` |
| Video | `/my-files/Sharing/Clips` |
| Other | `/my-files/Sharing/Files` |

Parent folders must already exist. The app does not call `filesystem create-folder` automatically. Backslashes in Proton remote paths are rejected by this draft rather than attempting to reproduce the CLI's path-escaping rules.

### Links and expiration

`sharing set-url` creates or updates a public link with the `viewer` role. The app reads `urlAccess.url` from JSON and accepts only an HTTPS URL on `drive.proton.me` whose path begins with `/urls/`.

Relative expiries are calculated at command construction and formatted as ISO 8601 UTC timestamps, for example `2026-01-08T00:00:00Z`. `never` omits `--expiration`.

The app does not pass `--password`. It does not verify how the CLI preserves or changes password and expiration settings on an existing link. Check those settings in Proton Drive before reusing a remote filename.

The documented sharing options do not provide a Filen-style `--no-download` flag. The app therefore hides the Filen download checkbox for Proton, preserves its Filen value, sets Proton jobs to `downloadable=False`, and describes the result as a viewer link rather than promising download prevention.

### References

- [Upload reference](https://developer.proton.me/drive-cli/reference/filesystem-upload)
- [Public-link reference](https://developer.proton.me/drive-cli/reference/sharing-set-url)
- [Sharing-status fields](https://developer.proton.me/drive-cli/reference/sharing-status)
- [Path reference](https://developer.proton.me/drive-cli/reference/paths)
- [Global options](https://developer.proton.me/drive-cli/reference/global-options)
- [JSON scripting guide](https://developer.proton.me/drive-cli/guides/scripting)
- [Installation and authentication](https://developer.proton.me/drive-cli/guides/get-started)

## Provider test matrix

Use mocked runners for automated tests and non-sensitive manual files for real checks.

| Check | Filen expectation | Proton expectation |
| --- | --- | --- |
| Upload arguments | Full remote destination | Source plus parent folder |
| Edited remote name | Remote path changes directly | Temporary hard link or copy supplies the basename |
| Failed upload | No public-link command | No public-link command |
| Same name | Warning that replacement may occur | New revision for differing content; identical content may skip |
| Expiry | Relative value passed to Filen | ISO 8601 UTC timestamp; `never` omits option |
| Downloads | Checkbox controls `--download`/`--no-download` | Viewer link; no download restriction promised |
| Existing link | Filen CLI behavior | Review password and expiration in Proton before sharing |
| URL parsing | Established Filen URL form | Validated Proton `urlAccess.url` JSON field |

When adding another provider, add independent configuration keys, validation, command construction, URL parsing, confirmation wording, tests, and documentation. Do not silently route a new provider through Filen or Proton assumptions.
