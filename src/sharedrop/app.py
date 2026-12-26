from __future__ import annotations

import json
import os
import sys
import threading
from pathlib import Path

from PySide6.QtCore import QCoreApplication, QMimeDatabase, QObject, Qt, QUrl, Signal
from PySide6.QtGui import (
    QCloseEvent,
    QDesktopServices,
    QDragEnterEvent,
    QDropEvent,
    QFontDatabase,
    QIcon,
)
from PySide6.QtWidgets import (
    QApplication,
    QCheckBox,
    QComboBox,
    QFileDialog,
    QFormLayout,
    QFrame,
    QGroupBox,
    QHBoxLayout,
    QLabel,
    QLineEdit,
    QMainWindow,
    QMessageBox,
    QPlainTextEdit,
    QProgressBar,
    QPushButton,
    QTabWidget,
    QVBoxLayout,
    QWidget,
)

from .core import (
    CATEGORY_IMAGE,
    CATEGORY_LABELS,
    CATEGORY_OTHER,
    CATEGORY_VIDEO,
    DEFAULT_CATEGORY_FOLDERS,
    EXPIRIES,
    PROVIDER_FILEN,
    PROVIDER_LABELS,
    PROVIDER_PROTON,
    PROTON_DEFAULT_CATEGORY_FOLDERS,
    ShareJob,
    ShareResult,
    clean_output,
    default_cli_command,
    detect_file_category,
    make_category_remote_path,
    normalize_cli_command,
    normalize_provider,
    remote_file_parts,
    run_job,
    validate_job,
)

def _env_config_path() -> Path | None:
    """Honor SHAREDROP_CONFIG, then the legacy FILEN_DROP_CONFIG override."""
    for variable in ("SHAREDROP_CONFIG", "FILEN_DROP_CONFIG"):
        value = os.environ.get(variable)
        if value:
            return Path(value)
    return None


CONFIG_PATH = _env_config_path() or Path.home() / ".config" / "sharedrop" / "config.json"
LEGACY_CONFIG_PATH = Path.home() / ".config" / "filen-drop" / "config.json"


def load_config() -> dict[str, object]:
    """Read the new config path first, then fall back to the legacy location."""
    candidates = [CONFIG_PATH]
    if LEGACY_CONFIG_PATH != CONFIG_PATH:
        candidates.append(LEGACY_CONFIG_PATH)
    for candidate in candidates:
        try:
            value = json.loads(candidate.read_text(encoding="utf-8"))
            return value if isinstance(value, dict) else {}
        except (OSError, ValueError):
            continue
    return {}


def themed_button(text: str, icon_name: str) -> QPushButton:
    """Use a desktop theme icon when one is available, without custom styling."""
    button = QPushButton(text)
    icon = QIcon.fromTheme(icon_name)
    if not icon.isNull():
        button.setIcon(icon)
    return button


class WorkerSignals(QObject):
    succeeded = Signal(object)
    failed = Signal(str)


class ShareDropWindow(QMainWindow):
    def __init__(self) -> None:
        super().__init__()
        self.source: Path | None = None
        self.result_url: str | None = None
        self.detected_category = CATEGORY_OTHER
        self.running = False
        self._worker: threading.Thread | None = None
        self.mime_database = QMimeDatabase()

        self.signals = WorkerSignals(self)
        self.signals.succeeded.connect(self._on_success)
        self.signals.failed.connect(self._on_error)

        self.setWindowTitle("ShareDrop")
        self.setMinimumSize(680, 560)
        self.resize(760, 640)
        self.setAcceptDrops(True)
        self._build_ui(load_config())
        self._connect_settings_save()
        self._update_provider_ui()
        self._update_category_hint()
        self._update_actions()
        self.statusBar().showMessage("Drop a file to begin.")

    def _build_ui(self, config: dict[str, object]) -> None:
        central = QWidget(self)
        outer = QVBoxLayout(central)
        outer.setContentsMargins(8, 8, 8, 8)

        provider_row = QHBoxLayout()
        provider_row.addWidget(QLabel("Storage provider:"))
        self.provider_box = QComboBox()
        self.provider_box.setObjectName("storageProvider")
        self.provider_box.addItem(PROVIDER_LABELS[PROVIDER_FILEN], PROVIDER_FILEN)
        self.provider_box.addItem(PROVIDER_LABELS[PROVIDER_PROTON], PROVIDER_PROTON)
        try:
            saved_provider = normalize_provider(config.get("provider", PROVIDER_FILEN))
        except ValueError:
            saved_provider = PROVIDER_FILEN
        provider_index = self.provider_box.findData(saved_provider)
        self.provider_box.setCurrentIndex(provider_index if provider_index >= 0 else 0)
        provider_row.addWidget(self.provider_box)
        provider_row.addStretch()
        outer.addLayout(provider_row)

        self.provider_hint = QLabel()
        self.provider_hint.setWordWrap(True)
        outer.addWidget(self.provider_hint)

        self.tabs = QTabWidget()
        self.tabs.setObjectName("mainTabs")
        self.share_tab = self._build_share_tab()
        self.settings_tab = self._build_settings_tab(config)
        self.activity_tab = self._build_activity_tab()
        self.tabs.addTab(self.share_tab, "Share")
        self.tabs.addTab(self.settings_tab, "Settings")
        self.tabs.addTab(self.activity_tab, "Activity")
        outer.addWidget(self.tabs)
        self.setCentralWidget(central)

    def _build_share_tab(self) -> QWidget:
        tab = QWidget()
        tab.setObjectName("shareTab")
        layout = QVBoxLayout(tab)
        layout.setContentsMargins(16, 16, 16, 16)
        layout.setSpacing(12)

        drop_frame = QFrame()
        drop_frame.setObjectName("dropArea")
        drop_frame.setFrameShape(QFrame.StyledPanel)
        drop_frame.setMinimumHeight(130)
        drop_layout = QVBoxLayout(drop_frame)
        drop_title = QLabel("Drop one file here")
        drop_title.setAlignment(Qt.AlignCenter)
        drop_layout.addWidget(drop_title)
        drop_subtitle = QLabel(
            "Photos, videos, and other files are supported. "
            "Nothing uploads until you review and confirm."
        )
        drop_subtitle.setAlignment(Qt.AlignCenter)
        drop_subtitle.setWordWrap(True)
        drop_layout.addWidget(drop_subtitle)
        self.browse_button = themed_button("Browse…", "document-open")
        self.browse_button.clicked.connect(self._browse)
        drop_layout.addWidget(self.browse_button, 0, Qt.AlignCenter)
        layout.addWidget(drop_frame)

        selected_group = QGroupBox("Selected file")
        selected_form = QFormLayout(selected_group)
        self.file_label = QLabel("No file selected")
        self.file_label.setWordWrap(True)
        self.file_label.setTextInteractionFlags(Qt.TextSelectableByMouse)
        selected_form.addRow("Local file:", self.file_label)

        self.category_box = QComboBox()
        self.category_box.setObjectName("fileCategory")
        self.category_box.addItem("Automatic (detect)", "auto")
        self.category_box.addItem(CATEGORY_LABELS[CATEGORY_IMAGE], CATEGORY_IMAGE)
        self.category_box.addItem(CATEGORY_LABELS[CATEGORY_VIDEO], CATEGORY_VIDEO)
        self.category_box.addItem(CATEGORY_LABELS[CATEGORY_OTHER], CATEGORY_OTHER)
        self.category_box.setToolTip(
            "Automatic uses desktop MIME information and filename extensions. "
            "Choose a type manually for an ambiguous or unrecognized file."
        )
        selected_form.addRow("File type:", self.category_box)
        self.category_hint = QLabel("Choose a file to detect its type.")
        self.category_hint.setWordWrap(True)
        selected_form.addRow("", self.category_hint)

        self.name_edit = QLineEdit()
        self.name_edit.setObjectName("publicFileName")
        self.name_edit.setPlaceholderText("Name used on the selected provider")
        self.name_edit.setClearButtonEnabled(True)
        self.name_edit.setAcceptDrops(False)
        selected_form.addRow("Public file name:", self.name_edit)
        name_hint = QLabel("Changing this does not rename the local file.")
        name_hint.setWordWrap(True)
        selected_form.addRow("", name_hint)
        layout.addWidget(selected_group)

        self.share_button = themed_button("Upload & Share…", "cloud-upload")
        self.share_button.setObjectName("uploadButton")
        self.share_button.setDefault(True)
        self.share_button.clicked.connect(self._review_and_start)
        layout.addWidget(self.share_button)

        self.progress = QProgressBar()
        self.progress.setRange(0, 0)
        self.progress.setTextVisible(False)
        self.progress.setVisible(False)
        layout.addWidget(self.progress)

        link_group = QGroupBox("Public link")
        link_layout = QVBoxLayout(link_group)
        self.link_edit = QLineEdit()
        self.link_edit.setReadOnly(True)
        self.link_edit.setAcceptDrops(False)
        self.link_edit.setPlaceholderText("Available after a successful upload")
        link_layout.addWidget(self.link_edit)
        link_buttons = QHBoxLayout()
        self.copy_button = themed_button("Copy link", "edit-copy")
        self.copy_button.clicked.connect(self._copy_link)
        link_buttons.addWidget(self.copy_button)
        self.open_button = themed_button("Open link", "go-next")
        self.open_button.clicked.connect(self._open_link)
        link_buttons.addWidget(self.open_button)
        link_buttons.addStretch()
        link_layout.addLayout(link_buttons)
        layout.addWidget(link_group)
        layout.addStretch()
        return tab

    def _build_settings_tab(self, config: dict[str, object]) -> QWidget:
        tab = QWidget()
        tab.setObjectName("settingsTab")
        layout = QVBoxLayout(tab)
        layout.setContentsMargins(16, 16, 16, 16)
        layout.setSpacing(12)

        def path_setting(key: str, fallback: str) -> str:
            raw_value = config.get(key, fallback)
            value = str(raw_value).strip() if raw_value is not None else ""
            return value or fallback

        def cli_row(edit: QLineEdit, button: QPushButton) -> QWidget:
            row = QWidget()
            row_layout = QHBoxLayout(row)
            row_layout.setContentsMargins(0, 0, 0, 0)
            row_layout.addWidget(edit)
            row_layout.addWidget(button)
            return row

        legacy_value = config.get("folder")
        legacy_folder = str(legacy_value).strip() if legacy_value is not None else ""
        video_fallback = legacy_folder or DEFAULT_CATEGORY_FOLDERS[CATEGORY_VIDEO]

        self.filen_paths_group = QGroupBox("Filen.io paths")
        filen_form = QFormLayout(self.filen_paths_group)
        saved_cli = str(config.get("cli", "")).strip()
        self.cli_edit = QLineEdit(saved_cli or default_cli_command(PROVIDER_FILEN))
        self.cli_edit.setObjectName("cliPath")
        self.cli_edit.setAcceptDrops(False)
        self.cli_browse_button = themed_button("Browse…", "document-open")
        self.cli_browse_button.clicked.connect(self._browse_cli)
        filen_form.addRow(
            "Filen CLI:",
            cli_row(self.cli_edit, self.cli_browse_button),
        )

        self.folder_edit = QLineEdit(path_setting("video_folder", video_fallback))
        self.folder_edit.setObjectName("remoteFolder")
        self.folder_edit.setAcceptDrops(False)
        filen_form.addRow("Video folder:", self.folder_edit)
        self.image_folder_edit = QLineEdit(
            path_setting("image_folder", DEFAULT_CATEGORY_FOLDERS[CATEGORY_IMAGE])
        )
        self.image_folder_edit.setObjectName("imageFolder")
        self.image_folder_edit.setAcceptDrops(False)
        filen_form.addRow("Photo folder:", self.image_folder_edit)
        self.other_folder_edit = QLineEdit(
            path_setting("other_folder", DEFAULT_CATEGORY_FOLDERS[CATEGORY_OTHER])
        )
        self.other_folder_edit.setObjectName("otherFolder")
        self.other_folder_edit.setAcceptDrops(False)
        filen_form.addRow("Other files folder:", self.other_folder_edit)
        filen_folder_hint = QLabel(
            "Defaults are subfolders of /Sharing. Enter full remote paths to "
            "change them. The previous folder setting is retained for videos."
        )
        filen_folder_hint.setWordWrap(True)
        filen_form.addRow("", filen_folder_hint)
        layout.addWidget(self.filen_paths_group)

        self.proton_paths_group = QGroupBox("Proton Drive paths")
        proton_form = QFormLayout(self.proton_paths_group)
        saved_proton_cli = str(config.get("proton_cli", "")).strip()
        self.proton_cli_edit = QLineEdit(
            saved_proton_cli or default_cli_command(PROVIDER_PROTON)
        )
        self.proton_cli_edit.setObjectName("protonCliPath")
        self.proton_cli_edit.setAcceptDrops(False)
        self.proton_cli_browse_button = themed_button("Browse…", "document-open")
        self.proton_cli_browse_button.clicked.connect(self._browse_cli)
        proton_form.addRow(
            "Proton Drive CLI:",
            cli_row(self.proton_cli_edit, self.proton_cli_browse_button),
        )

        self.proton_folder_edit = QLineEdit(
            path_setting(
                "proton_video_folder",
                PROTON_DEFAULT_CATEGORY_FOLDERS[CATEGORY_VIDEO],
            )
        )
        self.proton_folder_edit.setObjectName("protonRemoteFolder")
        self.proton_folder_edit.setAcceptDrops(False)
        proton_form.addRow("Video folder:", self.proton_folder_edit)
        self.proton_image_folder_edit = QLineEdit(
            path_setting(
                "proton_image_folder",
                PROTON_DEFAULT_CATEGORY_FOLDERS[CATEGORY_IMAGE],
            )
        )
        self.proton_image_folder_edit.setObjectName("protonImageFolder")
        self.proton_image_folder_edit.setAcceptDrops(False)
        proton_form.addRow("Photo folder:", self.proton_image_folder_edit)
        self.proton_other_folder_edit = QLineEdit(
            path_setting(
                "proton_other_folder",
                PROTON_DEFAULT_CATEGORY_FOLDERS[CATEGORY_OTHER],
            )
        )
        self.proton_other_folder_edit.setObjectName("protonOtherFolder")
        self.proton_other_folder_edit.setAcceptDrops(False)
        proton_form.addRow("Other files folder:", self.proton_other_folder_edit)
        proton_folder_hint = QLabel(
            "Defaults are subfolders of /my-files/Sharing. Parent folders must "
            "already exist. An edited remote name uses a temporary hard link "
            "or copy; the original local file is not renamed."
        )
        proton_folder_hint.setWordWrap(True)
        proton_form.addRow("", proton_folder_hint)
        layout.addWidget(self.proton_paths_group)

        link_group = QGroupBox("Public link")
        link_form = QFormLayout(link_group)
        self.expiry_box = QComboBox()
        self.expiry_box.setObjectName("linkExpiry")
        self.expiry_box.addItems(EXPIRIES)
        expiry = str(config.get("expires", "7d"))
        expiry_index = self.expiry_box.findText(expiry)
        self.expiry_box.setCurrentIndex(
            expiry_index if expiry_index >= 0 else self.expiry_box.findText("7d")
        )
        link_form.addRow("Link expires:", self.expiry_box)
        self.expiry_hint = QLabel()
        self.expiry_hint.setWordWrap(True)
        link_form.addRow("", self.expiry_hint)

        self.download_check = QCheckBox("Allow viewers to download the file")
        self.download_check.setChecked(bool(config.get("downloadable", False)))
        link_form.addRow("", self.download_check)
        self.download_hint = QLabel()
        self.download_hint.setWordWrap(True)
        link_form.addRow("", self.download_hint)
        layout.addWidget(link_group)

        save_hint = QLabel("Settings are saved automatically and when the app closes.")
        save_hint.setWordWrap(True)
        layout.addWidget(save_hint)
        appearance_hint = QLabel(
            "Theme, colors, and font follow your desktop settings. "
            "ShareDrop applies no custom style, palette, or font family."
        )
        appearance_hint.setWordWrap(True)
        layout.addWidget(appearance_hint)
        security_hint = QLabel(
            "ShareDrop never stores your Filen or Proton Drive password, API key, "
            "or session token. Authenticate each CLI separately."
        )
        security_hint.setWordWrap(True)
        layout.addWidget(security_hint)
        unofficial_hint = QLabel(
            "ShareDrop is an unofficial third-party frontend. It does not bundle "
            "either CLI or use Proton branding."
        )
        unofficial_hint.setWordWrap(True)
        layout.addWidget(unofficial_hint)
        layout.addStretch()
        return tab

    def _build_activity_tab(self) -> QWidget:
        tab = QWidget()
        tab.setObjectName("activityTab")
        layout = QVBoxLayout(tab)
        layout.setContentsMargins(16, 16, 16, 16)

        self.log = QPlainTextEdit()
        self.log.setObjectName("activityLog")
        self.log.setReadOnly(True)
        self.log.setAcceptDrops(False)
        self.log.setPlaceholderText("Upload activity appears here.")
        layout.addWidget(self.log)

        buttons = QHBoxLayout()
        self.copy_log_button = themed_button("Copy log", "edit-copy")
        self.copy_log_button.clicked.connect(self._copy_log)
        buttons.addWidget(self.copy_log_button)
        self.clear_log_button = themed_button("Clear log", "edit-clear")
        self.clear_log_button.clicked.connect(self.log.clear)
        buttons.addWidget(self.clear_log_button)
        buttons.addStretch()
        layout.addLayout(buttons)
        return tab

    def _connect_settings_save(self) -> None:
        self.provider_box.currentIndexChanged.connect(self._provider_changed)
        for edit in (
            self.cli_edit,
            self.folder_edit,
            self.image_folder_edit,
            self.other_folder_edit,
            self.proton_cli_edit,
            self.proton_folder_edit,
            self.proton_image_folder_edit,
            self.proton_other_folder_edit,
        ):
            edit.editingFinished.connect(self._settings_changed)
        self.expiry_box.currentTextChanged.connect(self._settings_changed)
        self.download_check.toggled.connect(self._settings_changed)
        self.category_box.currentIndexChanged.connect(self._category_changed)

    def _settings_changed(self, *_args: object) -> None:
        self._save_config()
        self._update_category_hint()

    def _provider_changed(self, *_args: object) -> None:
        if self.running:
            return
        self.result_url = None
        self.link_edit.clear()
        self._save_config()
        self._update_provider_ui()
        self._update_category_hint()
        self._update_actions()
        self._append_log(f"Selected provider: {PROVIDER_LABELS[self._selected_provider()]}")

    def _category_changed(self, *_args: object) -> None:
        self._update_category_hint()

    def _selected_provider(self) -> str:
        return normalize_provider(self.provider_box.currentData())

    def _cli_edit_for_provider(self, provider: str) -> QLineEdit:
        if provider == PROVIDER_FILEN:
            return self.cli_edit
        if provider == PROVIDER_PROTON:
            return self.proton_cli_edit
        raise ValueError("Unsupported storage provider.")

    def _update_provider_ui(self) -> None:
        provider = self._selected_provider()
        is_filen = provider == PROVIDER_FILEN
        self.filen_paths_group.setVisible(is_filen)
        self.proton_paths_group.setVisible(not is_filen)
        self.provider_hint.setText(
            "Filen.io CLI: existing /Sharing destinations and Filen public-link options."
            if is_filen
            else "Proton Drive CLI: /my-files/Sharing defaults; parent folders must already exist."
        )
        self.name_edit.setPlaceholderText(
            "Name used on Filen" if is_filen else "Name used on Proton Drive"
        )
        self.download_check.setVisible(is_filen)
        self.download_check.setEnabled(is_filen and not self.running)
        self.download_hint.setText(
            "This toggle applies to Filen links only."
            if is_filen
            else "Proton Drive creates a viewer link. It has no equivalent to Filen's "
            "--no-download option, so this app does not promise a download restriction. "
            "Check existing Proton link settings before sharing."
        )
        self.expiry_hint.setText(
            "Filen accepts these relative expiry values."
            if is_filen
            else "Proton Drive receives an ISO 8601 UTC timestamp calculated from "
            "this value. 'never' omits the expiration option; verify existing link settings."
        )

    @staticmethod
    def _local_paths(urls: list[QUrl]) -> list[Path]:
        return [Path(url.toLocalFile()) for url in urls if url.isLocalFile()]

    def dragEnterEvent(self, event: QDragEnterEvent) -> None:
        paths = self._local_paths(event.mimeData().urls())
        if not self.running and paths:
            event.acceptProposedAction()
        else:
            event.ignore()

    def dropEvent(self, event: QDropEvent) -> None:
        if self.running:
            event.ignore()
            return
        urls = event.mimeData().urls()
        paths = self._local_paths(urls)
        if len(urls) != 1 or len(paths) != 1:
            QMessageBox.information(
                self,
                "One file at a time",
                "Please drop exactly one local file.",
            )
            event.ignore()
            return
        self.set_source(paths[0])
        event.acceptProposedAction()

    def _browse(self) -> None:
        if self.running:
            return
        start = str(self.source.parent) if self.source else str(Path.home())
        selected, _ = QFileDialog.getOpenFileName(
            self,
            "Choose a file to share",
            start,
            "All files (*)",
        )
        if selected:
            self.set_source(selected)

    def _browse_cli(self) -> None:
        if self.running:
            return
        provider = self._selected_provider()
        edit = self._cli_edit_for_provider(provider)
        selected, _ = QFileDialog.getOpenFileName(
            self,
            f"Choose the {PROVIDER_LABELS[provider]} CLI executable",
            str(Path.home()),
            "All files (*)",
        )
        if selected:
            edit.setText(selected)
            self._save_config()

    def set_source(self, value: str | Path) -> None:
        path = Path(value).expanduser()
        try:
            resolved = path.resolve(strict=True)
        except (OSError, RuntimeError) as exc:
            QMessageBox.warning(
                self,
                "File not found",
                f"Not a readable file:\n{path}\n\n{exc}",
            )
            return
        if not resolved.is_file():
            QMessageBox.warning(
                self,
                "File not found",
                f"Not a readable file:\n{resolved}",
            )
            return

        self.source = resolved
        self.result_url = None
        mime_type = self.mime_database.mimeTypeForFile(str(resolved))
        self.detected_category = detect_file_category(resolved, mime_type.name())
        self.category_box.setCurrentIndex(0)
        self.file_label.setText(str(resolved))
        self.file_label.setToolTip(str(resolved))
        self.name_edit.setText(resolved.name)
        self.link_edit.clear()
        self._update_category_hint()
        self._append_log(
            f"Selected: {resolved} "
            f"(detected {CATEGORY_LABELS[self.detected_category]})"
        )
        self._update_actions()
        self.tabs.setCurrentWidget(self.share_tab)
        self.statusBar().showMessage("Ready to review. Nothing has been uploaded.")

    def _selected_category(self) -> str:
        selected = str(self.category_box.currentData() or "auto")
        if selected == "auto":
            selected = self.detected_category
        if selected not in CATEGORY_LABELS:
            raise ValueError("Unsupported file category.")
        return selected

    def _folder_edit_for_category(self, category: str) -> QLineEdit:
        provider = self._selected_provider()
        if provider == PROVIDER_FILEN:
            if category == CATEGORY_IMAGE:
                return self.image_folder_edit
            if category == CATEGORY_VIDEO:
                return self.folder_edit
            if category == CATEGORY_OTHER:
                return self.other_folder_edit
        elif provider == PROVIDER_PROTON:
            if category == CATEGORY_IMAGE:
                return self.proton_image_folder_edit
            if category == CATEGORY_VIDEO:
                return self.proton_folder_edit
            if category == CATEGORY_OTHER:
                return self.proton_other_folder_edit
        raise ValueError("Unsupported file category or storage provider.")

    def _update_category_hint(self) -> None:
        if self.source is None:
            self.category_hint.setText("Choose a file to detect its type.")
            return
        try:
            category = self._selected_category()
            provider = self._selected_provider()
            folder = self._folder_edit_for_category(category).text().strip()
        except ValueError:
            self.category_hint.setText("Choose a valid file type and destination folder.")
            return
        detected = CATEGORY_LABELS[self.detected_category]
        if str(self.category_box.currentData() or "auto") == "auto":
            route = f"Detected type: {detected}."
        else:
            route = (
                f"Detected type: {detected}; "
                f"manual type: {CATEGORY_LABELS[category]}."
            )
        self.category_hint.setText(
            f"{route} Provider: {PROVIDER_LABELS[provider]}. "
            f"Destination folder: {folder or '(not set)'}"
        )

    def _current_job(self) -> tuple[ShareJob, str]:
        if self.source is None:
            raise ValueError("Choose a file first.")
        provider = self._selected_provider()
        cli = normalize_cli_command(self._cli_edit_for_provider(provider).text())
        category = self._selected_category()
        if provider == PROVIDER_FILEN:
            folders = {
                CATEGORY_IMAGE: self.image_folder_edit.text(),
                CATEGORY_VIDEO: self.folder_edit.text(),
                CATEGORY_OTHER: self.other_folder_edit.text(),
            }
        else:
            folders = {
                CATEGORY_IMAGE: self.proton_image_folder_edit.text(),
                CATEGORY_VIDEO: self.proton_folder_edit.text(),
                CATEGORY_OTHER: self.proton_other_folder_edit.text(),
            }
        remote = make_category_remote_path(category, folders, self.name_edit.text())
        job = ShareJob(
            source=self.source,
            remote=remote,
            expires=self.expiry_box.currentText(),
            downloadable=(
                self.download_check.isChecked() if provider == PROVIDER_FILEN else False
            ),
            category=category,
            provider=provider,
        )
        validate_job(job, cli)
        return job, cli

    def _review_and_start(self) -> None:
        if self.running or self.source is None:
            return
        try:
            job, cli = self._current_job()
        except ValueError as exc:
            QMessageBox.warning(self, "Check the settings", str(exc))
            return

        self._cli_edit_for_provider(job.provider).setText(cli)
        self._save_config()
        provider_label = PROVIDER_LABELS[job.provider]
        if job.provider == PROVIDER_FILEN:
            downloads = "allowed" if job.downloadable else "not allowed"
            expiry_text = job.expires
            link_text = f"Viewer downloads: {downloads}"
            conflict_text = "The Filen CLI may replace an existing remote file with the same name."
            staging_text = ""
        else:
            expiry_text = f"{job.expires} (converted to an ISO 8601 UTC timestamp at upload)"
            link_text = "Link role: viewer; Proton Drive controls viewer downloads"
            conflict_text = (
                "For a differing same-name file, Proton Drive creates a new revision; "
                "identical content may be skipped. Check any existing Proton link "
                "password and expiration settings before sharing."
            )
            _parent, remote_name = remote_file_parts(job.remote)
            staging_text = ""
            if job.source.expanduser().resolve().name != remote_name:
                staging_text = (
                    " A temporary hard link or copy with the edited remote name "
                    "will be used and removed afterward."
                )

        confirmation = (
            "Upload and share this file publicly?\n\n"
            f"Provider: {provider_label}\n"
            f"File type: {CATEGORY_LABELS[job.category]}\n"
            f"Local file: {job.source}\n"
            f"Destination: {job.remote}\n"
            f"Link expiry: {expiry_text}\n"
            f"{link_text}\n\n"
            "This creates or updates a public link. "
            "The local file will not be renamed. "
            f"{conflict_text}{staging_text}"
        )
        answer = QMessageBox.warning(
            self,
            "Confirm public upload",
            confirmation,
            QMessageBox.Yes | QMessageBox.Cancel,
            QMessageBox.Cancel,
        )
        if answer != QMessageBox.Yes:
            return

        self.result_url = None
        self.link_edit.clear()
        self._set_running(True)
        self.statusBar().showMessage(
            f"Uploading to {provider_label} and creating the public link…"
        )
        self._append_log(
            f"Starting {provider_label} {CATEGORY_LABELS[job.category].lower()} "
            f"upload to {job.remote}"
        )
        self._worker = threading.Thread(
            target=self._worker_run,
            args=(job, cli),
            daemon=True,
        )
        self._worker.start()

    def _worker_run(self, job: ShareJob, cli: str) -> None:
        try:
            result = run_job(job, cli)
        except Exception as exc:
            self.signals.failed.emit(str(exc))
        else:
            self.signals.succeeded.emit(result)

    def _on_success(self, result: ShareResult) -> None:
        self.result_url = result.url
        self.link_edit.setText(result.url)
        self._append_log(result.log)
        self._set_running(False)
        if self._copy_text(result.url, "Public link created and copied to the clipboard."):
            return
        self.statusBar().showMessage("Public link created. Use Copy link to copy it.")

    def _on_error(self, detail: str) -> None:
        self._append_log(detail)
        self._set_running(False)
        self.statusBar().showMessage("Failed. See the Activity tab for details.")
        self.tabs.setCurrentWidget(self.activity_tab)
        QMessageBox.critical(
            self,
            "Upload failed",
            f"{detail[:1600]}\n\nFull details are in the Activity tab.",
        )

    def _set_running(self, running: bool) -> None:
        self.running = running
        self.progress.setVisible(running)
        for widget in (
            self.provider_box,
            self.browse_button,
            self.cli_edit,
            self.cli_browse_button,
            self.folder_edit,
            self.image_folder_edit,
            self.other_folder_edit,
            self.proton_cli_edit,
            self.proton_cli_browse_button,
            self.proton_folder_edit,
            self.proton_image_folder_edit,
            self.proton_other_folder_edit,
            self.expiry_box,
            self.download_check,
        ):
            widget.setEnabled(not running)
        self._update_provider_ui()
        self._update_actions()

    def _update_actions(self) -> None:
        has_source = self.source is not None
        self.provider_box.setEnabled(not self.running)
        self.category_box.setEnabled(has_source and not self.running)
        self.name_edit.setEnabled(has_source and not self.running)
        self.share_button.setEnabled(has_source and not self.running)
        has_result = self.result_url is not None
        self.copy_button.setEnabled(has_result)
        self.open_button.setEnabled(has_result)

    def _copy_text(self, text: str, success_message: str) -> bool:
        clipboard = QApplication.clipboard()
        if clipboard is None:
            return False
        clipboard.setText(text)
        self.statusBar().showMessage(success_message)
        return True

    def _copy_link(self) -> None:
        if self.result_url and not self._copy_text(self.result_url, "Link copied to the clipboard."):
            self.statusBar().showMessage("Clipboard access failed. Select the link and copy it manually.")

    def _copy_log(self) -> None:
        text = self.log.toPlainText()
        if not text:
            self.statusBar().showMessage("The activity log is empty.")
            return
        if not self._copy_text(text, "Activity log copied to the clipboard."):
            self.statusBar().showMessage("Clipboard access failed.")

    def _open_link(self) -> None:
        if not self.result_url:
            return
        if not QDesktopServices.openUrl(QUrl(self.result_url)):
            self.statusBar().showMessage("Could not open the link in your browser.")

    def _append_log(self, value: str) -> None:
        text = clean_output(value).strip()
        if not text:
            return
        self.log.appendPlainText(text)
        current = self.log.toPlainText()
        if len(current) > 16000:
            self.log.setPlainText(current[-12000:])
        scrollbar = self.log.verticalScrollBar()
        scrollbar.setValue(scrollbar.maximum())

    def _save_config(self) -> None:
        config = {
            "provider": self._selected_provider(),
            "cli": normalize_cli_command(self.cli_edit.text()),
            "folder": self.folder_edit.text(),
            "image_folder": self.image_folder_edit.text(),
            "video_folder": self.folder_edit.text(),
            "other_folder": self.other_folder_edit.text(),
            "proton_cli": normalize_cli_command(self.proton_cli_edit.text()),
            "proton_image_folder": self.proton_image_folder_edit.text(),
            "proton_video_folder": self.proton_folder_edit.text(),
            "proton_other_folder": self.proton_other_folder_edit.text(),
            "expires": self.expiry_box.currentText(),
            "downloadable": self.download_check.isChecked(),
        }
        try:
            CONFIG_PATH.parent.mkdir(parents=True, exist_ok=True)
            temporary = CONFIG_PATH.with_suffix(".tmp")
            temporary.write_text(json.dumps(config, indent=2), encoding="utf-8")
            os.chmod(temporary, 0o600)
            temporary.replace(CONFIG_PATH)
        except OSError as exc:
            self._append_log(f"Could not save settings: {exc}")

    def closeEvent(self, event: QCloseEvent) -> None:
        if self.running:
            QMessageBox.information(
                self,
                "Upload in progress",
                "Please wait for the current upload to finish before closing the app.",
            )
            event.ignore()
            return
        self._save_config()
        event.accept()


def _prefer_system_kde_theme() -> None:
    """Follow the Plasma theme when a compatible system Qt 6 is present.

    PyInstaller's PySide6 runtime hook overwrites QT_PLUGIN_PATH with the
    bundled plugins, so the system plugin directory is added through the Qt
    API instead of the environment. Qt refuses plugins built for a different
    Qt version, so other systems keep the bundled default look. No style,
    palette, or stylesheet is forced here.
    """
    desktop = os.environ.get("XDG_CURRENT_DESKTOP") or os.environ.get("DESKTOP_SESSION") or ""
    tokens = set(desktop.replace(":", " ").split())
    if not tokens.intersection({"KDE", "kde", "plasma", "Plasma"}):
        return
    system_plugins = Path("/usr/lib/qt6/plugins")
    if not (system_plugins / "platformthemes" / "KDEPlasmaPlatformTheme6.so").is_file():
        return
    os.environ.setdefault("QT_QPA_PLATFORMTHEME", "kde")
    QCoreApplication.addLibraryPath(str(system_plugins))


def create_application(arguments: list[str]) -> QApplication:
    _prefer_system_kde_theme()
    qt_app = QApplication(arguments)
    qt_app.setApplicationName("sharedrop")
    qt_app.setApplicationDisplayName("ShareDrop")
    qt_app.setOrganizationName("ShareDrop")
    qt_app.setDesktopFileName("sharedrop")

    # Use the desktop's general system font. Do not force a widget style,
    # palette, stylesheet, font family, or font size: Plasma should provide them.
    qt_app.setFont(QFontDatabase.systemFont(QFontDatabase.GeneralFont))
    return qt_app


def main() -> int:
    qt_app = create_application(sys.argv)
    window = ShareDropWindow()
    window.show()

    arguments = [argument for argument in sys.argv[1:] if argument]
    if len(arguments) > 1:
        QMessageBox.warning(
            window,
            "One file at a time",
            "ShareDrop accepts one file per launch. No file was selected.",
        )
    elif arguments:
        window.set_source(arguments[0])
    return qt_app.exec()
