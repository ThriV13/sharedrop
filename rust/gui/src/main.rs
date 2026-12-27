//! ShareDrop GUI entry point: QApplication (via the C++ helper, so tray
//! menus work) + QQmlApplicationEngine loading the QML module built by
//! build.rs.

mod controller;

use std::pin::Pin;

use cxx_qt::casting::Upcast;
use cxx_qt_lib::{QQmlApplicationEngine, QQmlEngine, QString, QUrl};

fn main() {
    // Follow the Plasma theme, mirroring the Python app's
    // _prefer_system_kde_theme: under Plasma, default QT_QPA_PLATFORMTHEME
    // to "kde" and add the system Qt plugin directory, so the KDE platform
    // theme plugin is found even when Qt itself is bundled (AppImage).
    let desktop = format!(
        "{}:{}",
        std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default(),
        std::env::var("DESKTOP_SESSION").unwrap_or_default()
    );
    let is_plasma = desktop
        .split(':')
        .any(|token| matches!(token, "KDE" | "kde" | "plasma" | "Plasma"));
    let has_kde_plugin =
        std::path::Path::new("/usr/lib/qt6/plugins/platformthemes/KDEPlasmaPlatformTheme6.so")
            .is_file();
    if is_plasma && has_kde_plugin && std::env::var_os("QT_QPA_PLATFORMTHEME").is_none() {
        std::env::set_var("QT_QPA_PLATFORMTHEME", "kde");
    }

    // QApplication (not plain QGuiApplication) so widget-based platform
    // fallbacks work — the tray icon context menu is a QMenu.
    let mut app = controller::create_application();
    if !controller::ensure_single_instance() {
        // Another instance is already running; it was asked to show its
        // window. Exit instead of starting a second instance.
        std::process::exit(0);
    }
    if let Some(mut app) = app.as_mut() {
        if is_plasma && has_kde_plugin {
            // Bundled-Qt builds (AppImage) need the system plugin directory
            // added explicitly; with system Qt it is already in the defaults.
            app.as_mut()
                .add_library_path(&QString::from("/usr/lib/qt6/plugins"));
        }
        app.as_mut().set_application_name(&QString::from("sharedrop"));
        app.as_mut()
            .set_application_display_name(&QString::from("ShareDrop"));
        app.as_mut()
            .set_application_version(&QString::from(env!("CARGO_PKG_VERSION")));
    }
    let mut engine = QQmlApplicationEngine::new();
    // Bundled-Qt builds (AppImage) also need the system QML module directory
    // so Plasma style modules (org.kde.breeze, org.kde.desktop) resolve when
    // present; with system Qt it is already in the default import paths.
    if std::path::Path::new("/usr/lib/qt6/qml").is_dir() {
        if let Some(engine) = engine.as_mut() {
            let qml_engine: Pin<&mut QQmlEngine> = engine.upcast_pin();
            qml_engine.add_import_path(&QString::from("/usr/lib/qt6/qml"));
        }
    }
    // Window icon from the embedded qrc resource (set via the C++ helper;
    // QML ApplicationWindow has no icon property in Qt 6). QIcon takes
    // resource paths with the :/ prefix, not qrc:/ URLs.
    controller::set_window_icon(":/icons/sharedrop.svg");
    if let Some(engine) = engine.as_mut() {
        engine.load(&QUrl::from("qrc:/qt/qml/com/sharedrop/app/qml/main.qml"));
    }
    if let Some(app) = app.as_mut() {
        // Propagate the exit code (the QML self-tests use Qt.exit(code)).
        std::process::exit(app.exec());
    }
}
