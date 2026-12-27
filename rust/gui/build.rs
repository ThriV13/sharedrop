use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    // QML module URI "com.sharedrop.app" (imported in QML as
    // `import com.sharedrop.app 1.0`); resources load from
    // qrc:/qt/qml/com/sharedrop/app/qml/main.qml.
    // Qt Core is always linked; Qt Gui/Qml/QuickControls come from the
    // cxx-qt-lib qt_full feature. System Qt 6 is linked dynamically, so
    // the link_qt_object_files feature (static Qt only) is not enabled.
    CxxQtBuilder::new_qml_module(QmlModule::new("com.sharedrop.app").qml_file("qml/main.qml"))
        .files(["src/controller.rs"])
        .qrc("resources.qrc")
        .include_dir("include")
        .build();
    // The C++ helper constructs a QApplication (QtWidgets) so the tray
    // context menu (QMenu) works, and uses QLocalServer/QLocalSocket
    // (QtNetwork) for the single-instance guard; cxx-qt-lib links neither.
    println!("cargo::rustc-link-lib=dylib=Qt6Widgets");
    println!("cargo::rustc-link-lib=dylib=Qt6Network");
    // include_dir does not emit rerun-if-changed itself.
    println!("cargo::rerun-if-changed=include/iconhelper.h");
}
