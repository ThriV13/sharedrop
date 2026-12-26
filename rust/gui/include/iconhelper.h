#pragma once

#include <QtCore/QString>
#include <QtGui/QGuiApplication>
#include <QtGui/QIcon>

// Set the application window icon from a resource path
// (e.g. qrc:/icons/sharedrop.svg). cxx-qt-lib has no QIcon wrapper,
// so this small header-only helper bridges the gap.
inline void sharedrop_set_window_icon(const QString& path)
{
    // QCoreApplication::instance() returns QCoreApplication*; cast back
    // to QGuiApplication (this helper is only called from the GUI app).
    if (auto* app = qobject_cast<QGuiApplication*>(QCoreApplication::instance())) {
        app->setWindowIcon(QIcon(path));
    }
}
