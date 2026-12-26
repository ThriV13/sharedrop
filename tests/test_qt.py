from __future__ import annotations

import json
import os
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

os.environ["QT_QPA_PLATFORM"] = "offscreen"
_CONFIG_DIR = tempfile.TemporaryDirectory()
os.environ["SHAREDROP_CONFIG"] = str(Path(_CONFIG_DIR.name) / "config.json")

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "src"))

from PySide6.QtGui import QFontDatabase  # noqa: E402
from PySide6.QtWidgets import QApplication  # noqa: E402

from sharedrop.app import ShareDropWindow, create_application, load_config  # noqa: E402
from sharedrop.core import (  # noqa: E402
    CATEGORY_IMAGE,
    CATEGORY_OTHER,
    CATEGORY_VIDEO,
    PROVIDER_FILEN,
    PROVIDER_PROTON,
)


class QtSmokeTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.qt_app = QApplication.instance() or create_application([])

    def setUp(self) -> None:
        self.load_config_patch = patch("sharedrop.app.load_config", return_value={})
        self.load_config_patch.start()
        self.addCleanup(self.load_config_patch.stop)
        self.window = ShareDropWindow()

    def tearDown(self) -> None:
        self.window.close()
        self.window.deleteLater()
        self.qt_app.processEvents()

    def test_three_tabs_and_system_font(self) -> None:
        self.assertEqual(self.window.tabs.count(), 3)
        self.assertEqual(
            [self.window.tabs.tabText(index) for index in range(3)],
            ["Share", "Settings", "Activity"],
        )
        expected_font = QFontDatabase.systemFont(QFontDatabase.GeneralFont)
        self.assertEqual(self.qt_app.font(), expected_font)
        self.assertEqual(self.qt_app.styleSheet(), "")
        self.assertEqual(self.window.styleSheet(), "")

    def test_editable_public_name_changes_only_remote_destination(self) -> None:
        source = Path(__file__).resolve()
        self.window.set_source(source)
        self.window.category_box.setCurrentIndex(2)
        self.window.folder_edit.setText("/Sharing/Clips")
        self.window.name_edit.setText("Renamed clip.py")

        job, _ = self.window._current_job()

        self.assertEqual(job.source, source)
        self.assertEqual(job.category, CATEGORY_VIDEO)
        self.assertEqual(job.remote, "/Sharing/Clips/Renamed clip.py")
        self.assertEqual(self.window.name_edit.text(), "Renamed clip.py")
        self.assertEqual(source.name, "test_qt.py")

    def test_invalid_public_name_is_rejected(self) -> None:
        self.window.set_source(Path(__file__).resolve())
        self.window.name_edit.setText("../clip.py")
        with self.assertRaises(ValueError):
            self.window._current_job()

    def test_automatic_category_routing(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            photo = Path(directory) / "photo.PNG"
            video = Path(directory) / "clip.MP4"
            other = Path(directory) / "notes.txt"
            for path in (photo, video, other):
                path.write_bytes(b"")

            self.window.image_folder_edit.setText("/Sharing/Images")
            self.window.folder_edit.setText("/Sharing/Videos")
            self.window.other_folder_edit.setText("/Sharing/Other")
            cases = (
                (photo, CATEGORY_IMAGE, "/Sharing/Images/photo.PNG"),
                (video, CATEGORY_VIDEO, "/Sharing/Videos/clip.MP4"),
                (other, CATEGORY_OTHER, "/Sharing/Other/notes.txt"),
            )
            for path, category, remote in cases:
                with self.subTest(path=path.name):
                    self.window.set_source(path)
                    job, _ = self.window._current_job()
                    self.assertEqual(job.category, category)
                    self.assertEqual(job.remote, remote)

    def test_manual_category_override(self) -> None:
        source = Path(__file__).resolve()
        self.window.set_source(source)
        self.window.category_box.setCurrentIndex(1)
        self.window.image_folder_edit.setText("/Sharing/Images")

        job, _ = self.window._current_job()

        self.assertEqual(job.category, CATEGORY_IMAGE)
        self.assertEqual(job.remote, "/Sharing/Images/test_qt.py")

    def test_category_folders_are_saved(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            config_path = Path(directory) / "config.json"
            with patch("sharedrop.app.CONFIG_PATH", config_path):
                self.window.image_folder_edit.setText("/Sharing/Images")
                self.window.folder_edit.setText("/Sharing/Videos")
                self.window.other_folder_edit.setText("/Sharing/Other")
                self.window._save_config()
                saved = json.loads(config_path.read_text(encoding="utf-8"))

            self.assertEqual(saved["image_folder"], "/Sharing/Images")
            self.assertEqual(saved["video_folder"], "/Sharing/Videos")
            self.assertEqual(saved["other_folder"], "/Sharing/Other")
            self.assertEqual(saved["folder"], "/Sharing/Videos")

    def test_legacy_folder_is_retained_for_videos(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            config_path = Path(directory) / "config.json"
            with (
                patch("sharedrop.app.CONFIG_PATH", config_path),
                patch(
                    "sharedrop.app.load_config",
                    return_value={"folder": "/Sharing/Clips"},
                ),
            ):
                legacy_window = ShareDropWindow()
                try:
                    self.assertEqual(legacy_window.folder_edit.text(), "/Sharing/Clips")
                    self.assertEqual(
                        legacy_window.image_folder_edit.text(),
                        "/Sharing/Photos",
                    )
                    self.assertEqual(
                        legacy_window.other_folder_edit.text(),
                        "/Sharing/Files",
                    )
                finally:
                    legacy_window.close()
                    legacy_window.deleteLater()
                    self.qt_app.processEvents()


    def test_provider_switch_preserves_independent_settings(self) -> None:
        source = Path(__file__).resolve()
        self.window.cli_edit.setText("/opt/filen")
        self.window.folder_edit.setText("/Sharing/Videos")
        self.window.proton_cli_edit.setText("/opt/proton-drive")
        self.window.proton_folder_edit.setText("/my-files/Sharing/Videos")

        self.window.provider_box.setCurrentIndex(1)
        self.window.set_source(source)
        self.window.category_box.setCurrentIndex(2)
        proton_job, proton_cli = self.window._current_job()
        self.assertEqual(proton_job.provider, PROVIDER_PROTON)
        self.assertEqual(proton_cli, "/opt/proton-drive")
        self.assertEqual(
            proton_job.remote,
            "/my-files/Sharing/Videos/test_qt.py",
        )

        self.window.provider_box.setCurrentIndex(0)
        filen_job, filen_cli = self.window._current_job()
        self.assertEqual(filen_job.provider, PROVIDER_FILEN)
        self.assertEqual(filen_cli, "/opt/filen")
        self.assertEqual(filen_job.remote, "/Sharing/Videos/test_qt.py")

    def test_provider_choice_and_proton_settings_are_saved(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            config_path = Path(directory) / "config.json"
            with patch("sharedrop.app.CONFIG_PATH", config_path):
                self.window.provider_box.setCurrentIndex(1)
                self.window.proton_cli_edit.setText("/opt/proton-drive")
                self.window.proton_image_folder_edit.setText(
                    "/my-files/Sharing/Images"
                )
                self.window._save_config()
                saved = json.loads(config_path.read_text(encoding="utf-8"))

            self.assertEqual(saved["provider"], PROVIDER_PROTON)
            self.assertEqual(saved["proton_cli"], "/opt/proton-drive")
            self.assertEqual(
                saved["proton_image_folder"],
                "/my-files/Sharing/Images",
            )
            self.assertEqual(saved["folder"], "/Sharing/Clips")

    def test_proton_does_not_apply_filen_download_toggle(self) -> None:
        source = Path(__file__).resolve()
        self.window.download_check.setChecked(True)
        self.window.provider_box.setCurrentIndex(1)
        self.window.set_source(source)
        self.window.category_box.setCurrentIndex(3)

        proton_job, _cli = self.window._current_job()
        self.assertFalse(proton_job.downloadable)
        self.assertTrue(self.window.download_check.isHidden())

        self.window.provider_box.setCurrentIndex(0)
        self.assertTrue(self.window.download_check.isChecked())
        filen_job, _cli = self.window._current_job()
        self.assertTrue(filen_job.downloadable)


class ConfigFallbackTests(unittest.TestCase):
    def test_legacy_config_is_used_when_new_path_is_missing(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            new_path = root / "new" / "config.json"
            legacy_path = root / "legacy" / "config.json"
            legacy_path.parent.mkdir(parents=True)
            legacy_path.write_text(json.dumps({"provider": "proton"}), encoding="utf-8")
            with (
                patch("sharedrop.app.CONFIG_PATH", new_path),
                patch("sharedrop.app.LEGACY_CONFIG_PATH", legacy_path),
            ):
                self.assertEqual(load_config(), {"provider": "proton"})

    def test_new_config_wins_over_legacy(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            new_path = root / "config.json"
            legacy_path = root / "legacy.json"
            new_path.write_text(json.dumps({"provider": "filen"}), encoding="utf-8")
            legacy_path.write_text(json.dumps({"provider": "proton"}), encoding="utf-8")
            with (
                patch("sharedrop.app.CONFIG_PATH", new_path),
                patch("sharedrop.app.LEGACY_CONFIG_PATH", legacy_path),
            ):
                self.assertEqual(load_config(), {"provider": "filen"})

    def test_missing_configs_return_empty_dict(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            with (
                patch("sharedrop.app.CONFIG_PATH", root / "new.json"),
                patch("sharedrop.app.LEGACY_CONFIG_PATH", root / "legacy.json"),
            ):
                self.assertEqual(load_config(), {})


if __name__ == "__main__":
    unittest.main()
