//! ShareDrop GUI entry point: QGuiApplication + QQmlApplicationEngine
//! loading the QML module built by build.rs.

mod controller;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};

fn main() {
    // Follow the Plasma theme: prefer the KDE platform theme when running
    // under Plasma (mirrors the Python app's _prefer_system_kde_theme).
    // cxx-qt links the system Qt 6, whose default plugin paths already
    // include /usr/lib/qt6/plugins (KDEPlasmaPlatformTheme6.so).
    if std::env::var_os("QT_QPA_PLATFORMTHEME").is_none() {
        let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
        let is_plasma = desktop
            .split(':')
            .any(|token| matches!(token, "KDE" | "kde" | "plasma" | "Plasma"));
        if is_plasma {
            std::env::set_var("QT_QPA_PLATFORMTHEME", "kde");
        }
    }

    let mut app = QGuiApplication::new();
    if let Some(mut app) = app.as_mut() {
        app.as_mut().set_application_name(&QString::from("sharedrop"));
        app.as_mut()
            .set_application_display_name(&QString::from("ShareDrop"));
        app.as_mut()
            .set_application_version(&QString::from(env!("CARGO_PKG_VERSION")));
    }
    let mut engine = QQmlApplicationEngine::new();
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
