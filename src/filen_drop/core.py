from __future__ import annotations

import json
import mimetypes
import os
import re
import shutil
import subprocess
import tempfile
from dataclasses import dataclass
from datetime import datetime, timedelta, timezone
from pathlib import Path
from typing import Callable, Iterator, Mapping, Sequence
from urllib.parse import urlsplit

PROVIDER_FILEN = "filen"
PROVIDER_PROTON = "proton"
PROVIDER_LABELS = {
    PROVIDER_FILEN: "Filen.io",
    PROVIDER_PROTON: "Proton Drive",
}
PROTON_REMOTE_ROOTS = ("/my-files", "/devices", "/shared-with-me")

EXPIRIES = ("never", "1h", "6h", "1d", "3d", "7d", "14d", "30d")
EXPIRY_DELTAS = {
    "1h": timedelta(hours=1),
    "6h": timedelta(hours=6),
    "1d": timedelta(days=1),
    "3d": timedelta(days=3),
    "7d": timedelta(days=7),
    "14d": timedelta(days=14),
    "30d": timedelta(days=30),
}
ANSI_RE = re.compile(r"\x1b\[[0-?]*[ -/]*[@-~]")
URL_RE = re.compile(r"https://app\.filen\.io/#/[^\s<>\"']+")

CATEGORY_IMAGE = "image"
CATEGORY_VIDEO = "video"
CATEGORY_OTHER = "other"
CATEGORY_LABELS = {
    CATEGORY_IMAGE: "Photo",
    CATEGORY_VIDEO: "Video",
    CATEGORY_OTHER: "Other",
}
DEFAULT_CATEGORY_FOLDERS = {
    CATEGORY_IMAGE: "/Sharing/Photos",
    CATEGORY_VIDEO: "/Sharing/Clips",
    CATEGORY_OTHER: "/Sharing/Files",
}
PROTON_DEFAULT_CATEGORY_FOLDERS = {
    CATEGORY_IMAGE: "/my-files/Sharing/Photos",
    CATEGORY_VIDEO: "/my-files/Sharing/Clips",
    CATEGORY_OTHER: "/my-files/Sharing/Files",
}
DEFAULT_FOLDERS_BY_PROVIDER = {
    PROVIDER_FILEN: DEFAULT_CATEGORY_FOLDERS,
    PROVIDER_PROTON: PROTON_DEFAULT_CATEGORY_FOLDERS,
}
GENERIC_MIME_TYPES = frozenset(
    {"", "application/octet-stream", "application/x-empty", "inode/x-empty", "text/plain"}
)

# MIME detection is primary. These suffixes cover common and camera/raw formats
# when the desktop MIME database has no registered type for a file.
IMAGE_EXTENSIONS = frozenset(
    (
        ".3fr .apng .ai .avif .bmp .cr2 .cr3 .crw .cur .dcx .dds .dib .dng "
        ".eps .epsf .epsi .exr .fits .fts .gif .hdr .heic .heif .icns "
        ".ico .iiq .j2k .jfif .jpe .jpeg .jp2 .jpf .jpx .jpg .jxl .kdc "
        ".mac .mef .mos .msp .nef .nrw .orf .pbm .pcx .pef .pfm .pgm "
        ".pic .pict .png .pnm .ppm .psb .psd .ptx .qoi .raf .ras .raw "
        ".rgb .rgba .rw2 .rwl .sfw .sgi .sr2 .srf .svg .svgz .tga .tif "
        ".tiff .vda .vst .webp .x3f .xbm .xpm"
    ).split()
)
VIDEO_EXTENSIONS = frozenset(
    (
        ".3g2 .3gp .asf .avi .dav .divx .f4v .flv .h264 .h265 .hevc .m2ts "
        ".m2v .m4v .mj2 .mjpeg .mjpg .mkv .mov .mp4 .mpeg .mpg .mts .mxf "
        ".ogv .qt .rm .rmvb .vob .webm .wmv .y4m"
    ).split()
)


def normalize_provider(value: object) -> str:
    normalized = str(value or PROVIDER_FILEN).strip().lower()
    if normalized not in PROVIDER_LABELS:
        raise ValueError("Unsupported storage provider.")
    return normalized


def normalize_cli_command(value: str) -> str:
    """Trim the command and expand a leading tilde without invoking a shell."""
    return os.path.expanduser(value.strip())


def default_cli_command(provider: str = PROVIDER_FILEN) -> str:
    """Find the selected CLI on PATH, then try common user install locations."""
    provider = normalize_provider(provider)
    executable = "filen" if provider == PROVIDER_FILEN else "proton-drive"
    discovered = shutil.which(executable)
    if discovered:
        return discovered

    if provider == PROVIDER_FILEN:
        standard = Path.home() / ".filen-cli" / "bin" / "filen"
        if standard.is_file():
            return str(standard)
        return "filen"

    for candidate in (
        Path.home() / ".local" / "bin" / "proton-drive",
        Path.home() / "proton-drive",
    ):
        if candidate.is_file():
            return str(candidate)
    return "proton-drive"


def default_category_folders(provider: str) -> dict[str, str]:
    provider = normalize_provider(provider)
    return dict(DEFAULT_FOLDERS_BY_PROVIDER[provider])


def detect_file_category(path: str | Path, mime_type: str | None = None) -> str:
    """Classify a file as image, video, or other without uploading it.

    A desktop MIME type can be supplied by the Qt UI. If it is generic or
    unavailable, a broad suffix fallback handles formats not registered with
    the desktop. Ambiguous files can be reclassified in the UI.
    """
    candidate = Path(path)
    if mime_type is None:
        mime_type = mimetypes.guess_type(candidate.name, strict=False)[0]
    normalized_mime = (mime_type or "").split(";", 1)[0].strip().lower()
    if normalized_mime.startswith("image/"):
        return CATEGORY_IMAGE
    if normalized_mime.startswith("video/"):
        return CATEGORY_VIDEO
    if normalized_mime and normalized_mime not in GENERIC_MIME_TYPES:
        return CATEGORY_OTHER

    suffix = candidate.suffix.lower()
    if suffix in IMAGE_EXTENSIONS:
        return CATEGORY_IMAGE
    if suffix in VIDEO_EXTENSIONS:
        return CATEGORY_VIDEO
    return CATEGORY_OTHER


class ShareError(RuntimeError):
    """An upload, rename preparation, or public-link operation failed."""


@dataclass(frozen=True)
class ShareJob:
    source: Path
    remote: str
    expires: str = "7d"
    downloadable: bool = False
    category: str = CATEGORY_OTHER
    provider: str = PROVIDER_FILEN


@dataclass(frozen=True)
class ShareResult:
    url: str
    log: str


def clean_output(value: str | None) -> str:
    return ANSI_RE.sub("", value or "")


def make_remote_path(folder: str, filename: str) -> str:
    folder = folder.strip()
    if not folder.startswith("/"):
        raise ValueError("The destination folder must be an absolute path.")
    if any(ord(char) < 32 for char in folder):
        raise ValueError("The destination folder contains unsupported control characters.")
    if ".." in folder.split("/"):
        raise ValueError("The destination folder cannot contain '..'.")
    if not filename or filename in (".", "..") or filename != filename.strip():
        raise ValueError("The file name is empty or has unsupported surrounding whitespace.")
    if "/" in filename or any(ord(char) < 32 for char in filename):
        raise ValueError("The file name contains unsupported characters.")

    parts = [part for part in folder.split("/") if part not in ("", ".")]
    normalized_folder = "/" + "/".join(parts)
    if normalized_folder == "/":
        return f"/{filename}"
    return f"{normalized_folder}/{filename}"


def make_category_remote_path(
    category: str,
    folders: Mapping[str, str],
    filename: str,
) -> str:
    """Build a destination from the folder assigned to a file category."""
    if category not in CATEGORY_LABELS:
        raise ValueError("Unsupported file category.")
    folder = folders.get(category, "")
    if not folder.strip():
        raise ValueError(
            f"Enter a destination folder for {CATEGORY_LABELS[category].lower()} files."
        )
    return make_remote_path(folder, filename)


def remote_file_parts(remote: str) -> tuple[str, str]:
    """Return the parent folder and basename required by Proton Drive."""
    parent, separator, name = remote.rpartition("/")
    if not separator or not parent or not name:
        raise ValueError("The remote file path must include a parent folder and file name.")
    return parent, name


def validate_job(job: ShareJob, cli: str) -> None:
    provider = normalize_provider(job.provider)
    provider_label = PROVIDER_LABELS[provider]
    if not normalize_cli_command(cli):
        raise ValueError(f"Enter the {provider_label} CLI command or its absolute path.")
    if job.category not in CATEGORY_LABELS:
        raise ValueError("Unsupported file category.")
    try:
        source = job.source.expanduser().resolve()
    except (OSError, RuntimeError) as exc:
        raise ValueError(f"Not a readable file: {job.source}") from exc
    if not source.is_file():
        raise ValueError(f"Not a readable file: {job.source}")
    if not job.remote.startswith("/") or ".." in job.remote.split("/"):
        raise ValueError("The remote file path must be absolute and cannot contain '..'.")
    if any(ord(char) < 32 for char in job.remote):
        raise ValueError("The remote file path contains unsupported control characters.")
    if job.expires not in EXPIRIES:
        raise ValueError(f"Unsupported link expiry: {job.expires}")

    if provider == PROVIDER_PROTON:
        parent, name = remote_file_parts(job.remote)
        if name in (".", "..") or name != name.strip():
            raise ValueError("The Proton Drive remote file name is invalid.")
        if not any(
            parent == root or parent.startswith(f"{root}/")
            for root in PROTON_REMOTE_ROOTS
        ):
            raise ValueError(
                "Proton Drive destinations must be under /my-files, /devices, "
                "or /shared-with-me."
            )
        if "\\" in job.remote:
            raise ValueError("Backslashes in Proton Drive remote paths are not supported.")


def proton_expiration(expires: str, now: datetime | None = None) -> str | None:
    """Convert the app's relative expiry to Proton's ISO 8601 UTC timestamp."""
    if expires == "never":
        return None
    try:
        delta = EXPIRY_DELTAS[expires]
    except KeyError as exc:
        raise ValueError(f"Unsupported link expiry: {expires}") from exc
    current = now or datetime.now(timezone.utc)
    if current.tzinfo is None:
        current = current.replace(tzinfo=timezone.utc)
    else:
        current = current.astimezone(timezone.utc)
    return (current + delta).isoformat(timespec="seconds").replace("+00:00", "Z")


def build_commands(
    job: ShareJob,
    cli: str = "filen",
    *,
    upload_source: str | Path | None = None,
    now: datetime | None = None,
) -> tuple[list[str], list[str]]:
    """Build provider-specific argument arrays without invoking a shell.

    Proton uploads into a parent folder and therefore uses the source basename.
    run_job supplies a temporary hard link or copy when the requested remote
    basename differs. Calling build_commands directly with such a mismatch is
    rejected rather than silently uploading under the wrong name.
    """
    cli = normalize_cli_command(cli)
    validate_job(job, cli)
    provider = normalize_provider(job.provider)
    if provider == PROVIDER_FILEN and upload_source is not None:
        raise ValueError("upload_source is only used for Proton Drive uploads.")

    source = Path(upload_source or job.source).expanduser().resolve()
    if provider == PROVIDER_FILEN:
        upload = [
            cli,
            "--no-input",
            "upload",
            "--resume",
            str(source),
            job.remote,
        ]
        public_link = [
            cli,
            "--no-input",
            "public-link",
            job.remote,
            "--expires",
            job.expires,
            "--no-password",
            "--download" if job.downloadable else "--no-download",
        ]
        return upload, public_link

    if not source.is_file():
        raise ValueError(f"Not a readable Proton Drive upload source: {source}")
    parent, remote_name = remote_file_parts(job.remote)
    if source.name != remote_name:
        raise ValueError(
            "Proton Drive source basename must match the remote filename; "
            "use run_job to prepare a temporary hard link or copy."
        )

    upload = [
        cli,
        "filesystem",
        "upload",
        "--json",
        "--skip-thumbnails",
        "--folder-conflict-strategy",
        "merge",
        "--file-conflict-strategy",
        "create-new-revision",
        str(source),
        parent,
    ]
    public_link = [
        cli,
        "sharing",
        "set-url",
        "--json",
        "--role",
        "viewer",
    ]
    expiration = proton_expiration(job.expires, now)
    if expiration is not None:
        public_link.extend(["--expiration", expiration])
    public_link.append(job.remote)
    return upload, public_link


def extract_public_url(output: str, provider: str = PROVIDER_FILEN) -> str | None:
    provider = normalize_provider(provider)
    if provider == PROVIDER_PROTON:
        return _extract_proton_public_url(output)
    match = URL_RE.search(clean_output(output))
    if not match:
        return None
    return match.group(0).rstrip(".,;")


def _json_objects(output: str) -> Iterator[object]:
    """Yield JSON values, tolerating non-JSON lines around CLI output."""
    text = clean_output(output).strip()
    if not text:
        return
    try:
        yield json.loads(text)
        return
    except ValueError:
        pass

    decoder = json.JSONDecoder()
    for index, character in enumerate(text):
        if character != "{":
            continue
        try:
            value, _end = decoder.raw_decode(text[index:])
        except ValueError:
            continue
        yield value


def _proton_url_from_object(value: object) -> str | None:
    if isinstance(value, list):
        for item in value:
            found = _proton_url_from_object(item)
            if found:
                return found
        return None
    if not isinstance(value, dict):
        return None

    access = value.get("urlAccess")
    if isinstance(access, dict):
        candidate = access.get("url")
        if isinstance(candidate, str):
            candidate = candidate.strip()
            try:
                parsed = urlsplit(candidate)
                valid = (
                    parsed.scheme.lower() == "https"
                    and parsed.hostname == "drive.proton.me"
                    and parsed.path.startswith("/urls/")
                    and parsed.username is None
                    and parsed.password is None
                )
            except ValueError:
                valid = False
            if valid:
                return candidate

    for nested in value.values():
        if isinstance(nested, (dict, list)):
            found = _proton_url_from_object(nested)
            if found:
                return found
    return None


def _extract_proton_public_url(output: str) -> str | None:
    for value in _json_objects(output):
        found = _proton_url_from_object(value)
        if found:
            return found
    return None


def _invoke(
    runner: Callable[..., subprocess.CompletedProcess[str]],
    command: Sequence[str],
    provider: str = PROVIDER_FILEN,
) -> str:
    env = os.environ.copy()
    env["NO_COLOR"] = "1"
    try:
        completed = runner(
            list(command),
            stdin=subprocess.DEVNULL,
            capture_output=True,
            text=True,
            errors="replace",
            check=False,
            env=env,
        )
    except OSError as exc:
        raise ShareError(f"Could not start {command[0]}: {exc}") from exc

    output = "\n".join(part for part in (completed.stdout, completed.stderr) if part)
    if completed.returncode != 0:
        action = command[2] if len(command) > 2 else command[0]
        detail = clean_output(output).strip()[-4000:]
        provider_label = PROVIDER_LABELS.get(provider, provider)
        raise ShareError(
            f"{provider_label} CLI {action} failed with exit code {completed.returncode}.\n{detail}"
        )
    return output


def _stage_proton_source(job: ShareJob, directory: str) -> Path:
    """Give Proton the requested basename without changing the source file."""
    _parent, remote_name = remote_file_parts(job.remote)
    source = job.source.expanduser().resolve()
    staged = Path(directory) / remote_name
    try:
        os.link(source, staged)
    except OSError:
        try:
            shutil.copy2(source, staged)
        except OSError as exc:
            raise ShareError(f"Could not prepare the Proton Drive upload: {exc}") from exc
    return staged


def _run_prepared_job(
    job: ShareJob,
    cli: str,
    runner: Callable[..., subprocess.CompletedProcess[str]],
    upload_source: Path | None,
    now: datetime | None,
) -> ShareResult:
    provider = normalize_provider(job.provider)
    upload_command, link_command = build_commands(
        job,
        cli,
        upload_source=upload_source,
        now=now,
    )
    upload_output = _invoke(runner, upload_command, provider)
    link_output = _invoke(runner, link_command, provider)
    url = extract_public_url(link_output, provider)
    if not url:
        if provider == PROVIDER_PROTON:
            raise ShareError("Proton Drive CLI did not return urlAccess.url in its JSON output.")
        detail = clean_output(link_output).strip()[-4000:]
        raise ShareError(f"Filen CLI did not return a public URL.\n{detail}")

    if provider == PROVIDER_PROTON:
        # Do not copy the full sharing JSON into Activity: it can contain
        # account or existing-link metadata that is not needed by the user.
        log = f"Proton Drive upload completed for {job.remote}\nPublic link created: {url}"
    else:
        log = f"{upload_output}\n{link_output}".strip()
    return ShareResult(url=url, log=log)


def run_job(
    job: ShareJob,
    cli: str = "filen",
    runner: Callable[..., subprocess.CompletedProcess[str]] | None = None,
    *,
    now: datetime | None = None,
) -> ShareResult:
    runner = runner or subprocess.run
    provider = normalize_provider(job.provider)
    cli = normalize_cli_command(cli)
    validate_job(job, cli)
    if provider == PROVIDER_PROTON:
        _parent, remote_name = remote_file_parts(job.remote)
        source_name = job.source.expanduser().resolve().name
        if source_name != remote_name:
            with tempfile.TemporaryDirectory(prefix="filen-drop-") as directory:
                staged = _stage_proton_source(job, directory)
                return _run_prepared_job(job, cli, runner, staged, now)
    return _run_prepared_job(job, cli, runner, None, now)
