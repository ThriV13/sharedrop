// ShareDrop Purpose plugin: adds "Upload with ShareDrop" to Dolphin's
// existing Share submenu (KDE Purpose framework). The job hands the selected
// file to the ShareDrop application, which shows its confirmation dialog.
#include <purpose/job.h>
#include <purpose/pluginbase.h>

#include <KPluginFactory>

#include <QJsonArray>
#include <QJsonObject>
#include <QProcess>
#include <QTimer>
#include <QUrl>

class ShareDropJob : public Purpose::Job
{
    Q_OBJECT

public:
    explicit ShareDropJob(QObject *parent = nullptr)
        : Purpose::Job(parent)
    {
    }

    void start() override
    {
        // Defer so the caller can finish connecting to our signals first.
        QTimer::singleShot(0, this, [this]() {
            const QJsonArray urls = data().value(QLatin1String("urls")).toArray();
            for (const QJsonValue &value : urls) {
                const QUrl url(value.toString());
                if (!url.isLocalFile()) {
                    continue;
                }
                const QString path = url.toLocalFile();
                // First local file wins, matching the application's own rule.
                // The application shows the window and its confirmation
                // dialog for files passed on the command line.
                if (!QProcess::startDetached(QStringLiteral("sharedrop"), {path})) {
                    QProcess::startDetached(QStringLiteral("/usr/bin/sharedrop"), {path});
                }
                break;
            }
            emitResult();
        });
    }
};

class ShareDropPlugin : public Purpose::PluginBase
{
    Q_OBJECT

public:
    using PluginBase::PluginBase;

    Purpose::Job *createJob() const override
    {
        return new ShareDropJob(nullptr);
    }
};

K_PLUGIN_FACTORY_WITH_JSON(ShareDrop, "sharedropplugin.json", registerPlugin<ShareDropPlugin>();)

#include "sharedropplugin.moc"
