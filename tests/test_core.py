from __future__ import annotations

import os
import subprocess
import sys
import unittest
from pathlib import Path
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "src"))

from filen_drop.core import (  # noqa: E402
    CATEGORY_IMAGE,
    CATEGORY_OTHER,
    CATEGORY_VIDEO,
    ShareError,
    ShareJob,
    build_commands,
    default_cli_command,
    detect_file_category,
    extract_public_url,
    make_category_remote_path,
    make_remote_path,
    run_job,
)


class CoreTests(unittest.TestCase):
    def setUp(self) -> None:
        self.source = Path(__file__).resolve()
        self.job = ShareJob(
            source=self.source,
            remote="/Replays/clip one.mp4",
            expires="7d",
            downloadable=False,
        )

    def test_remote_path_normalizes_folder(self) -> None:
        self.assertEqual(
            make_remote_path("/Replays//clips/./", "clip.mp4"),
            "/Replays/clips/clip.mp4",
        )
        self.assertEqual(make_remote_path("/", "clip.mp4"), "/clip.mp4")

    def test_remote_path_rejects_parent_traversal(self) -> None:
        with self.assertRaises(ValueError):
            make_remote_path("/Replays/../Private", "clip.mp4")

    def test_commands_use_argv_and_requested_public_settings(self) -> None:
        upload, link = build_commands(self.job, "/opt/Filen CLI/filen")
        self.assertEqual(
            upload,
            [
                "/opt/Filen CLI/filen",
                "--no-input",
                "upload",
                "--resume",
                str(self.source),
                "/Replays/clip one.mp4",
            ],
        )
        self.assertEqual(
            link,
            [
                "/opt/Filen CLI/filen",
                "--no-input",
                "public-link",
                "/Replays/clip one.mp4",
                "--expires",
                "7d",
                "--no-password",
                "--no-download",
            ],
        )

    def test_extract_url_from_noisy_ansi_output(self) -> None:
        output = "\x1b[32mPublic link saved.\x1b[0m\nhttps://app.filen.io/#/f/abc%23key\n"
        self.assertEqual(extract_public_url(output), "https://app.filen.io/#/f/abc%23key")

    def test_run_job_uploads_then_creates_link(self) -> None:
        commands: list[list[str]] = []

        def fake_runner(command: list[str], **kwargs: object) -> subprocess.CompletedProcess[str]:
            commands.append(command)
            if command[2] == "upload":
                return subprocess.CompletedProcess(command, 0, "Uploaded\n", "")
            return subprocess.CompletedProcess(
                command,
                0,
                "Public link saved.\nhttps://app.filen.io/#/f/abc%23key\n",
                "",
            )

        result = run_job(self.job, runner=fake_runner)
        self.assertEqual([command[2] for command in commands], ["upload", "public-link"])
        self.assertEqual(result.url, "https://app.filen.io/#/f/abc%23key")

    def test_failed_upload_does_not_create_public_link(self) -> None:
        commands: list[list[str]] = []

        def fake_runner(command: list[str], **kwargs: object) -> subprocess.CompletedProcess[str]:
            commands.append(command)
            return subprocess.CompletedProcess(command, 1, "", "upload failed")

        with self.assertRaises(ShareError):
            run_job(self.job, runner=fake_runner)
        self.assertEqual(len(commands), 1)

    def test_missing_url_is_an_error(self) -> None:
        def fake_runner(command: list[str], **kwargs: object) -> subprocess.CompletedProcess[str]:
            return subprocess.CompletedProcess(command, 0, "Done", "")

        with self.assertRaises(ShareError):
            run_job(self.job, runner=fake_runner)

    def test_editable_public_filename_is_used_in_remote_path(self) -> None:
        self.assertEqual(
            make_remote_path("/Sharing/Clips", "Renamed clip.mp4"),
            "/Sharing/Clips/Renamed clip.mp4",
        )

    def test_public_filename_rejects_paths_and_surrounding_whitespace(self) -> None:
        for filename in ("../clip.mp4", "folder/clip.mp4", " clip.mp4", "clip.mp4 "):
            with self.subTest(filename=filename), self.assertRaises(ValueError):
                make_remote_path("/Sharing/Clips", filename)

    def test_cli_home_is_expanded_without_a_shell(self) -> None:
        with patch.dict(os.environ, {"HOME": "/home/test"}):
            upload, link = build_commands(self.job, "~/bin/filen")
        self.assertEqual(upload[0], "/home/test/bin/filen")
        self.assertEqual(link[0], "/home/test/bin/filen")

    def test_default_cli_falls_back_to_standard_install(self) -> None:
        with (
            patch("filen_drop.core.shutil.which", return_value=None),
            patch("filen_drop.core.Path.home", return_value=Path("/home/test")),
            patch("filen_drop.core.Path.is_file", return_value=True),
        ):
            self.assertEqual(
                default_cli_command(),
                "/home/test/.filen-cli/bin/filen",
            )

    def test_detects_image_video_and_other_files(self) -> None:
        self.assertEqual(
            detect_file_category(Path("photo.unknown"), "image/x-custom"),
            CATEGORY_IMAGE,
        )
        self.assertEqual(
            detect_file_category(Path("clip.mp4"), "video/mp4"),
            CATEGORY_VIDEO,
        )
        self.assertEqual(
            detect_file_category(Path("document.pdf"), "application/pdf"),
            CATEGORY_OTHER,
        )

    def test_extension_fallback_handles_generic_mime_and_case(self) -> None:
        self.assertEqual(
            detect_file_category(Path("PHOTO.PNG"), "application/octet-stream"),
            CATEGORY_IMAGE,
        )
        self.assertEqual(
            detect_file_category(Path("CLIP.MP4"), "application/octet-stream"),
            CATEGORY_VIDEO,
        )
        self.assertEqual(
            detect_file_category(Path("archive.bin"), "application/octet-stream"),
            CATEGORY_OTHER,
        )

    def test_category_remote_path_uses_the_selected_folder(self) -> None:
        folders = {
            CATEGORY_IMAGE: "/Sharing/Photos",
            CATEGORY_VIDEO: "/Sharing/Clips",
            CATEGORY_OTHER: "/Sharing/Files",
        }
        self.assertEqual(
            make_category_remote_path(CATEGORY_IMAGE, folders, "photo.png"),
            "/Sharing/Photos/photo.png",
        )
        self.assertEqual(
            make_category_remote_path(CATEGORY_VIDEO, folders, "clip.mp4"),
            "/Sharing/Clips/clip.mp4",
        )
        self.assertEqual(
            make_category_remote_path(CATEGORY_OTHER, folders, "notes.txt"),
            "/Sharing/Files/notes.txt",
        )

    def test_category_remote_path_rejects_invalid_category_or_folder(self) -> None:
        with self.assertRaises(ValueError):
            make_category_remote_path("unknown", {}, "file.txt")
        with self.assertRaises(ValueError):
            make_category_remote_path(CATEGORY_OTHER, {}, "file.txt")
        with self.assertRaises(ValueError):
            make_category_remote_path(
                CATEGORY_IMAGE,
                {CATEGORY_IMAGE: "/Sharing/../Private"},
                "photo.png",
            )


if __name__ == "__main__":
    unittest.main()
