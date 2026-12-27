//! Backend QObject exposed to QML as `Controller` (module com.sharedrop.app).
//!
//! Wires the QML UI to the Qt-free `sharedrop-core` crate: configuration
//! load/save, file selection with category detection, pre-flight validation,
//! and the upload worker (background thread -> run_job -> queued UI updates).
//! The provider invariants (argument-array CLI invocation, failed-upload
//! short-circuit before any link command, remote-only rename) live in
//! sharedrop-core and are covered by its test suite.

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qurl.h");
        type QUrl = cxx_qt_lib::QUrl;
        include!("iconhelper.h");
        fn sharedrop_set_window_icon(path: &QString);
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, provider)]
        #[qproperty(QString, source_path)]
        #[qproperty(QString, remote_name)]
        #[qproperty(QString, category)]
        #[qproperty(QString, detected_category)]
        #[qproperty(bool, category_auto)]
        #[qproperty(QString, status_text)]
        #[qproperty(QString, result_url)]
        #[qproperty(QString, activity_log)]
        #[qproperty(QString, config_path)]
        #[qproperty(QString, filen_cli)]
        #[qproperty(QString, filen_image_folder)]
        #[qproperty(QString, filen_video_folder)]
        #[qproperty(QString, filen_other_folder)]
        #[qproperty(QString, proton_cli)]
        #[qproperty(QString, proton_image_folder)]
        #[qproperty(QString, proton_video_folder)]
        #[qproperty(QString, proton_other_folder)]
        #[qproperty(QString, expires)]
        #[qproperty(bool, running)]
        #[qproperty(bool, downloadable)]
        #[namespace = "sharedrop"]
        type Controller = super::ControllerRust;

        #[qinvokable]
        fn initialize(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "saveSettings"]
        fn save_settings(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "savePreferences"]
        fn save_preferences(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "setSourceUrl"]
        fn set_source_url(self: Pin<&mut Self>, url: &QUrl);

        #[qinvokable]
        #[cxx_name = "startUpload"]
        fn start_upload(self: Pin<&mut Self>);
    }

    impl cxx_qt::Threading for Controller {}
}

use core::pin::Pin;
use std::path::PathBuf;

use cxx_qt::Threading;
use cxx_qt_lib::{QString, QUrl};
use sharedrop_core::{
    config_path, detect_file_category, load_config, run_job, save_config, validate_job, Config,
    ShareJob, CATEGORY_IMAGE, CATEGORY_OTHER, CATEGORY_VIDEO, PROVIDER_PROTON,
};

#[derive(Default)]
pub struct ControllerRust {
    provider: QString,
    source_path: QString,
    remote_name: QString,
    category: QString,
    detected_category: QString,
    category_auto: bool,
    status_text: QString,
    result_url: QString,
    activity_log: QString,
    config_path: QString,
    filen_cli: QString,
    filen_image_folder: QString,
    filen_video_folder: QString,
    filen_other_folder: QString,
    proton_cli: QString,
    proton_image_folder: QString,
    proton_video_folder: QString,
    proton_other_folder: QString,
    expires: QString,
    running: bool,
    downloadable: bool,
}

/// Append one entry to an existing log text.
fn append_entry(existing: &str, entry: &str) -> String {
    if existing.is_empty() {
        entry.to_string()
    } else {
        format!("{existing}\n{entry}")
    }
}

/// Set the application window icon from a resource path. QML
/// ApplicationWindow has no icon property in Qt 6 and cxx-qt-lib has no
/// QIcon wrapper, so this goes through the C++ helper in iconhelper.h.
pub fn set_window_icon(path: &str) {
    ffi::sharedrop_set_window_icon(&QString::from(path));
}

impl ffi::Controller {
    /// Load the configuration into the UI properties (called once from QML).
    pub fn initialize(mut self: Pin<&mut Self>) {
        let config = load_config();
        self.as_mut().set_provider(QString::from(config.provider));
        self.as_mut().set_filen_cli(QString::from(config.cli));
        self.as_mut()
            .set_filen_image_folder(QString::from(config.image_folder));
        self.as_mut()
            .set_filen_video_folder(QString::from(config.video_folder));
        self.as_mut()
            .set_filen_other_folder(QString::from(config.other_folder));
        self.as_mut().set_proton_cli(QString::from(config.proton_cli));
        self.as_mut()
            .set_proton_image_folder(QString::from(config.proton_image_folder));
        self.as_mut()
            .set_proton_video_folder(QString::from(config.proton_video_folder));
        self.as_mut()
            .set_proton_other_folder(QString::from(config.proton_other_folder));
        self.as_mut().set_expires(QString::from(config.expires));
        self.as_mut().set_downloadable(config.downloadable);
        self.as_mut().set_config_path(QString::from(
            config_path().display().to_string(),
        ));
        self.as_mut()
            .set_category(QString::from(CATEGORY_OTHER));
        self.as_mut().set_category_auto(true);
        self.set_status_text(QString::from("Ready"));
    }

    /// Snapshot the current property values into a Config. Shared by the
    /// explicit Save settings button and the automatic preference saves.
    fn config_snapshot(&self) -> Config {
        Config {
            provider: self.provider().to_string(),
            cli: self.filen_cli().to_string(),
            // Legacy key: mirrors the video folder on save (Python behavior).
            folder: self.filen_video_folder().to_string(),
            image_folder: self.filen_image_folder().to_string(),
            video_folder: self.filen_video_folder().to_string(),
            other_folder: self.filen_other_folder().to_string(),
            proton_cli: self.proton_cli().to_string(),
            proton_image_folder: self.proton_image_folder().to_string(),
            proton_video_folder: self.proton_video_folder().to_string(),
            proton_other_folder: self.proton_other_folder().to_string(),
            expires: self.expires().to_string(),
            downloadable: *self.downloadable(),
        }
    }

    /// Persist the settings properties to the configuration file
    /// (atomic temp-file + rename, mode 0600, handled by sharedrop-core).
    pub fn save_settings(mut self: Pin<&mut Self>) {
        let config = self.config_snapshot();
        match save_config(&config) {
            Ok(()) => {
                self.as_mut()
                    .set_status_text(QString::from("Settings saved."));
                let entry = format!("Settings saved to {}", config_path().display());
                let log = append_entry(&self.activity_log().to_string(), &entry);
                self.set_activity_log(QString::from(log));
            }
            Err(error) => {
                self.set_status_text(QString::from(format!(
                    "Could not save settings: {error}"
                )));
            }
        }
    }

    /// Persist the Share-tab preferences (provider, link expiry, download
    /// preference) immediately when they change, so the last used values are
    /// remembered without pressing Save settings. Quiet on success: no status
    /// or activity-log noise.
    pub fn save_preferences(mut self: Pin<&mut Self>) {
        if let Err(error) = save_config(&self.config_snapshot()) {
            self.as_mut().set_status_text(QString::from(format!(
                "Could not save settings: {error}"
            )));
        }
    }

    /// Handle a file chosen in the QML FileDialog: store the local path,
    /// detect the category, and prefill the editable remote name. The local
    /// file is never renamed; the edited name applies to the upload only.
    pub fn set_source_url(mut self: Pin<&mut Self>, url: &QUrl) {
        let scheme = url.scheme().map(|s| s.to_string()).unwrap_or_default();
        let path = url.path().to_string();
        if (!scheme.is_empty() && scheme != "file") || path.is_empty() {
            self.set_status_text(QString::from("Please choose a local file."));
            return;
        }
        let source = PathBuf::from(&path);
        let category = detect_file_category(&source, None);
        let remote_name = source
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        self.as_mut().set_source_path(QString::from(path));
        self.as_mut()
            .set_detected_category(QString::from(category));
        self.as_mut().set_remote_name(QString::from(remote_name));
        self.as_mut().set_result_url(QString::from(""));
        self.set_status_text(QString::from("File selected."));
    }

    /// Validate on the UI thread (pure checks, no CLI is invoked), then run
    /// the upload on a background thread and queue the outcome back onto the
    /// Qt event loop.
    pub fn start_upload(mut self: Pin<&mut Self>) {
        if *self.running() {
            return;
        }
        // Gather Send-able data before spawning the worker (QString is not Send).
        let provider = self.provider().to_string();
        let source_path = self.source_path().to_string();
        let remote_name = self.remote_name().to_string();
        // Effective category: the detected one in automatic mode, otherwise
        // the manual override (mirrors the Python app's "auto" combo data).
        let category = if *self.category_auto() {
            self.detected_category().to_string()
        } else {
            self.category().to_string()
        };
        let expires = self.expires().to_string();
        let downloadable = *self.downloadable();
        let filen_cli = self.filen_cli().to_string();
        let proton_cli = self.proton_cli().to_string();
        let filen_folders = [
            self.filen_image_folder().to_string(),
            self.filen_video_folder().to_string(),
            self.filen_other_folder().to_string(),
        ];
        let proton_folders = [
            self.proton_image_folder().to_string(),
            self.proton_video_folder().to_string(),
            self.proton_other_folder().to_string(),
        ];

        if source_path.is_empty() {
            self.set_status_text(QString::from("Choose a file to upload."));
            return;
        }
        if remote_name.trim().is_empty() {
            self.set_status_text(QString::from("Enter a remote file name."));
            return;
        }
        let cli = if provider == PROVIDER_PROTON {
            proton_cli
        } else {
            filen_cli
        };
        let folders = if provider == PROVIDER_PROTON {
            &proton_folders
        } else {
            &filen_folders
        };
        let folder = match category.as_str() {
            CATEGORY_IMAGE => &folders[0],
            CATEGORY_VIDEO => &folders[1],
            _ => &folders[2],
        };
        if folder.trim().is_empty() {
            self.set_status_text(QString::from("Choose a destination folder in Settings."));
            return;
        }
        let remote = format!("{}/{}", folder.trim_end_matches('/'), remote_name.trim());
        let job = ShareJob {
            source: PathBuf::from(&source_path),
            remote,
            expires,
            downloadable,
            category,
            provider: provider.clone(),
        };

        // Pure pre-flight validation on the UI thread: no CLI is invoked here.
        if let Err(error) = validate_job(&job, &cli) {
            let message = error.to_string();
            self.as_mut()
                .set_status_text(QString::from(message.as_str()));
            let log = append_entry(&self.activity_log().to_string(), &message);
            self.set_activity_log(QString::from(log));
            return;
        }

        self.as_mut().set_running(true);
        self.as_mut().set_result_url(QString::from(""));
        self.as_mut().set_status_text(QString::from(
            "Uploading and creating the public link...",
        ));

        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            // None runner -> sharedrop-core's default_runner (argument-array
            // invocation, no shell). None now -> current time for Proton expiry.
            let result = run_job(&job, &cli, None, None);
            // Queue the outcome onto the Qt event loop. .ok() per the cxx-qt
            // docs: the object may have been destroyed in the meantime.
            let _ = qt_thread.queue(move |mut controller| {
                controller.as_mut().set_running(false);
                match result {
                    Ok(share) => {
                        controller
                            .as_mut()
                            .set_result_url(QString::from(share.url.as_str()));
                        controller
                            .as_mut()
                            .set_status_text(QString::from("Upload complete."));
                        let log =
                            append_entry(&controller.activity_log().to_string(), &share.log);
                        controller.set_activity_log(QString::from(log));
                    }
                    Err(error) => {
                        let message = format!("Failed: {error}");
                        controller
                            .as_mut()
                            .set_status_text(QString::from(message.as_str()));
                        let log =
                            append_entry(&controller.activity_log().to_string(), &message);
                        controller.set_activity_log(QString::from(log));
                    }
                }
            });
        });
    }
}
