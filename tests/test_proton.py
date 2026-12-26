from __future__ import annotations

import json
import subprocess
import sys
import tempfile
import unittest
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "src"))

from filen_drop.core import (  # noqa: E402
    CATEGORY_OTHER,
    PROVIDER_PROTON,
    ShareError,
    ShareJob,
    build_commands,
    default_category_folders,
    extract_public_url,
    proton_expiration,
    run_job,
    validate_job,
)

PROTON_URL = "https://drive.proton.me/urls/abc123#public-key"
FIXED_NOW = datetime(2026, 1, 1, 0, 0, 0, tzinfo=timezone.utc)


class ProtonCoreTests(unittest.TestCase):
    def setUp(self) -> None:
        self.source = Path(__file__).resolve()

    def make_job(self, remote: str, expires: str = "7d") -> ShareJob:
        return ShareJob(
            source=self.source,
            remote=remote,
            expires=expires,
            category=CATEGORY_OTHER,
            provider=PROVIDER_PROTON,
        )

    def test_proton_commands_use_parent_folder_and_json_link(self) -> None:
        remote = f"/my-files/Sharing/Files/{self.source.name}"
        upload, link = build_commands(
            self.make_job(remote),
            "/opt/Proton Drive/proton-drive",
            now=FIXED_NOW,
        )
        self.assertEqual(
            upload,
            [
                "/opt/Proton Drive/proton-drive",
                "filesystem",
                "upload",
                "--json",
                "--skip-thumbnails",
                "--folder-conflict-strategy",
                "merge",
                "--file-conflict-strategy",
                "create-new-revision",
                str(self.source),
                "/my-files/Sharing/Files",
            ],
        )
        self.assertEqual(
            link,
            [
                "/opt/Proton Drive/proton-drive",
                "sharing",
                "set-url",
                "--json",
                "--role",
                "viewer",
                "--expiration",
                "2026-01-08T00:00:00Z",
                remote,
            ],
        )

    def test_proton_expiration_is_iso_and_never_omits_option(self) -> None:
        self.assertEqual(
            proton_expiration("1h", FIXED_NOW),
            "2026-01-01T01:00:00Z",
        )
        self.assertIsNone(proton_expiration("never", FIXED_NOW))
        _upload, link = build_commands(
            self.make_job(
                f"/my-files/Sharing/Files/{self.source.name}",
                expires="never",
            ),
            "proton-drive",
            now=FIXED_NOW,
        )
        self.assertNotIn("--expiration", link)

    def test_proton_url_is_read_from_json_with_surrounding_noise(self) -> None:
        output = "CLI notice\n" + json.dumps({"urlAccess": {"url": PROTON_URL}}) + "\n"
        self.assertEqual(extract_public_url(output, PROVIDER_PROTON), PROTON_URL)
        self.assertIsNone(
            extract_public_url(
                json.dumps({"urlAccess": {"url": "https://example.invalid/urls/abc"}}),
                PROVIDER_PROTON,
            )
        )
        self.assertIsNone(extract_public_url("not json", PROVIDER_PROTON))

    def test_proton_run_job_stages_an_edited_remote_name(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            source = Path(directory) / "original.txt"
            source.write_bytes(b"proton test content")
            remote = "/my-files/Sharing/Files/renamed.txt"
            job = ShareJob(
                source=source,
                remote=remote,
                category=CATEGORY_OTHER,
                provider=PROVIDER_PROTON,
            )
            commands: list[list[str]] = []
            staged_paths: list[Path] = []

            def fake_runner(command: list[str], **kwargs: object) -> subprocess.CompletedProcess[str]:
                commands.append(command)
                if command[1:3] == ["filesystem", "upload"]:
                    staged = Path(command[-2])
                    staged_paths.append(staged)
                    self.assertEqual(staged.name, "renamed.txt")
                    self.assertEqual(staged.read_bytes(), b"proton test content")
                    return subprocess.CompletedProcess(
                        command,
                        0,
                        json.dumps({"transferredItems": 1, "failedItems": 0}),
                        "",
                    )
                if command[1:3] == ["sharing", "set-url"]:
                    return subprocess.CompletedProcess(
                        command,
                        0,
                        json.dumps({"urlAccess": {"url": PROTON_URL}}),
                        "",
                    )
                raise AssertionError(f"Unexpected command: {command}")

            result = run_job(
                job,
                "proton-drive",
                runner=fake_runner,
                now=FIXED_NOW,
            )

            self.assertEqual(result.url, PROTON_URL)
            self.assertEqual(len(commands), 2)
            self.assertEqual(commands[0][-1], "/my-files/Sharing/Files")
            self.assertEqual(commands[1][-1], remote)
            self.assertEqual(source.name, "original.txt")
            self.assertEqual(source.read_bytes(), b"proton test content")
            self.assertEqual(len(staged_paths), 1)
            self.assertFalse(staged_paths[0].exists())

    def test_proton_failed_upload_does_not_create_a_link(self) -> None:
        commands: list[list[str]] = []

        def fake_runner(command: list[str], **kwargs: object) -> subprocess.CompletedProcess[str]:
            commands.append(command)
            return subprocess.CompletedProcess(command, 1, "", "upload failed")

        job = self.make_job(f"/my-files/Sharing/Files/{self.source.name}")
        with self.assertRaises(ShareError) as caught:
            run_job(job, "proton-drive", runner=fake_runner)
        self.assertEqual(len(commands), 1)
        self.assertIn("Proton Drive", str(caught.exception))

    def test_proton_rejects_invalid_root_and_unprepared_name_mismatch(self) -> None:
        with self.assertRaises(ValueError):
            validate_job(
                self.make_job(f"/Sharing/Files/{self.source.name}"),
                "proton-drive",
            )
        with self.assertRaises(ValueError):
            build_commands(
                self.make_job("/my-files/Sharing/Files/renamed.py"),
                "proton-drive",
                now=FIXED_NOW,
            )

    def test_proton_default_folders_are_under_my_files(self) -> None:
        folders = default_category_folders(PROVIDER_PROTON)
        self.assertEqual(folders["image"], "/my-files/Sharing/Photos")
        self.assertEqual(folders["video"], "/my-files/Sharing/Clips")
        self.assertEqual(folders["other"], "/my-files/Sharing/Files")


if __name__ == "__main__":
    unittest.main()
