#pragma once

#include <memory>

#include <QtCore/QByteArray>
#include <QtCore/QObject>
#include <QtCore/QString>
#include <QtCore/QVector>
#include <QtGui/QClipboard>
#include <QtGui/QGuiApplication>
#include <QtGui/QIcon>
#include <QtWidgets/QApplication>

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

// Copy text to the desktop clipboard (used by the tray notification
// click action). cxx-qt-lib has no QClipboard wrapper.
inline void sharedrop_copy_to_clipboard(const QString& text)
{
    if (auto* app = qobject_cast<QGuiApplication*>(QCoreApplication::instance())) {
        if (auto* clipboard = app->clipboard()) {
            clipboard->setText(text);
        }
    }
}

// Create the application object as a QApplication (QtWidgets), returned as
// its base QGuiApplication for cxx-qt-lib. A QApplication (not just
// QGuiApplication) is required so widget-based platform fallbacks work —
// notably the tray icon context menu (QMenu), which aborts under a plain
// QGuiApplication. Mirrors cxx-qt-lib's qguiapplicationNew: Qt keeps
// references to argc/argv, so the argument storage is parented to the
// application object to keep it alive for the app's lifetime.
inline std::unique_ptr<QGuiApplication> sharedrop_create_application(const QVector<QByteArray>& args)
{
    struct ArgsData : public QObject {
        QVector<QByteArray> storage;
        QVector<char*> argv;
        int argc = 0;
        explicit ArgsData(const QVector<QByteArray>& a) : storage(a)
        {
            argv.reserve(storage.size() + 1);
            for (const QByteArray& arg : storage)
                argv.append(const_cast<char*>(arg.constData()));
            argv.append(nullptr);
            argc = storage.size();
        }
    };

    auto* data = new ArgsData(args);
    std::unique_ptr<QGuiApplication> app(new QApplication(data->argc, data->argv.data()));
    data->setParent(app.get());
    return app;
}
