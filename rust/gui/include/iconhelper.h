#pragma once

#include <memory>

#include <QtCore/QByteArray>
#include <QtCore/QLockFile>
#include <QtCore/QObject>
#include <QtCore/QStandardPaths>
#include <QtCore/QString>
#include <QtCore/QVector>
#include <QtGui/QClipboard>
#include <QtGui/QGuiApplication>
#include <QtGui/QIcon>
#include <QtGui/QWindow>
#include <QtNetwork/QLocalServer>
#include <QtNetwork/QLocalSocket>
#include <QtWidgets/QApplication>

#ifdef Q_OS_UNIX
#include <unistd.h>
#endif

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

// Single-instance guard. The first instance holds a lock file and listens on
// a local socket; any later launch connects to that socket, asks the running
// instance to show its window, and exits. Returns true for the primary
// instance; false when another instance is already running (the caller should
// exit). Per-user socket/lock names keep different users independent.
inline bool sharedrop_ensure_single_instance()
{
#ifdef Q_OS_UNIX
    QString suffix = QString::number(static_cast<unsigned long>(getuid()));
#else
    QString suffix = QStringLiteral("default");
#endif
    // Test isolation: SHAREDROP_INSTANCE_SUFFIX overrides the per-UID suffix
    // so headless tests never collide with a running desktop instance
    // (same pattern as SHAREDROP_CONFIG / SHAREDROP_AUTOSTART_DIR).
    const QString suffixOverride = qEnvironmentVariable("SHAREDROP_INSTANCE_SUFFIX");
    if (!suffixOverride.isEmpty())
        suffix = suffixOverride;
    const QString runtimeDir =
        QStandardPaths::writableLocation(QStandardPaths::RuntimeLocation);
    const QString socketName = QStringLiteral("sharedrop-") + suffix;

    static QLockFile lock(runtimeDir + QStringLiteral("/sharedrop-") + suffix +
                          QStringLiteral(".lock"));
    if (!lock.tryLock(200)) {
        // Another instance holds the lock: ask it to show its window. Retry
        // briefly to cover the primary's startup window before it listens.
        for (int attempt = 0; attempt < 10; ++attempt) {
            QLocalSocket socket;
            socket.connectToServer(socketName);
            if (socket.waitForConnected(300)) {
                socket.write("show\n");
                socket.flush();
                socket.waitForBytesWritten(300);
                break;
            }
        }
        return false;
    }

    // Primary instance: listen for show requests from later launches.
    static QLocalServer* server = nullptr;
    if (!server) {
        QLocalServer::removeServer(socketName); // stale socket from a dead instance
        server = new QLocalServer();
        server->listen(socketName);
        QObject::connect(server, &QLocalServer::newConnection, []() {
            while (server->hasPendingConnections()) {
                QLocalSocket* socket = server->nextPendingConnection();
                socket->deleteLater();
            }
            qInfo() << "ShareDrop: show request from another instance";
            for (QWindow* window : QGuiApplication::allWindows()) {
                window->show();
                window->raise();
                window->requestActivate();
            }
        });
    }
    return true;
}
