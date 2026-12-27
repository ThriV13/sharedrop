// Headless test for the ShareDrop Purpose plugin. Mirrors the way the Purpose
// framework itself loads plugins (src/configuration.cpp): KPluginMetaData +
// KPluginFactory::instantiatePlugin<QObject> + dynamic_cast to
// Purpose::PluginBase, then runs the job with one file URL.
// Usage: sharedropplugintest <plugin.so> <file-url>
#include <purpose/job.h>
#include <purpose/pluginbase.h>

#include <KPluginFactory>
#include <KPluginMetaData>

#include <QCoreApplication>
#include <QDebug>
#include <QJsonArray>
#include <QJsonObject>
#include <QTimer>

int main(int argc, char **argv)
{
    QCoreApplication app(argc, argv);
    if (argc < 3) {
        qWarning() << "usage: sharedropplugintest <plugin.so> <file-url>";
        return 2;
    }

    const QString pluginFile = QString::fromLocal8Bit(argv[1]);
    const KPluginMetaData metaData(pluginFile);
    qInfo() << "PLUGIN-TEST metaData valid:" << metaData.isValid()
            << "name:" << metaData.name()
            << "id:" << metaData.pluginId();
    const QJsonObject raw = metaData.rawData();
    qInfo() << "PLUGIN-TEST ActionDisplay:" << raw.value(QLatin1String("X-Purpose-ActionDisplay")).toString()
            << "ActionDisplay[pl]:" << raw.value(QLatin1String("X-Purpose-ActionDisplay[pl]")).toString();
    qInfo() << "PLUGIN-TEST PluginTypes:" << raw.value(QLatin1String("X-Purpose-PluginTypes"))
            << "Constraints:" << raw.value(QLatin1String("X-Purpose-Constraints"));

    // Same instantiation call as Purpose::Configuration::createJob().
    auto pluginResult = KPluginFactory::instantiatePlugin<QObject>(metaData, nullptr, QVariantList());
    if (!pluginResult) {
        qWarning() << "PLUGIN-TEST instantiate failed:" << pluginResult.errorString;
        return 1;
    }
    Purpose::PluginBase *plugin = dynamic_cast<Purpose::PluginBase *>(pluginResult.plugin);
    if (!plugin) {
        qWarning() << "PLUGIN-TEST dynamic_cast to Purpose::PluginBase failed for"
                   << pluginResult.plugin->metaObject()->className();
        return 1;
    }
    qInfo() << "PLUGIN-TEST plugin instance OK:" << plugin->metaObject()->className();

    qInfo() << "PLUGIN-TEST step: before createJob";
    Purpose::Job *job = plugin->createJob();
    qInfo() << "PLUGIN-TEST step: after createJob" << job;
    if (!job) {
        qWarning() << "PLUGIN-TEST createJob returned null";
        return 1;
    }
    QJsonObject data;
    data.insert(QStringLiteral("urls"), QJsonArray{QString::fromLocal8Bit(argv[2])});
    job->setData(data);
    // KJob defaults to autoDelete=true and would delete itself on emitResult;
    // disable that so this test can delete the job deterministically.
    job->setAutoDelete(false);
    qInfo() << "PLUGIN-TEST step: after setData";
    job->start();
    qInfo() << "PLUGIN-TEST step: after start";

    // The job defers its work with QTimer::singleShot(0); run the loop briefly.
    QTimer::singleShot(3000, &app, &QCoreApplication::quit);
    app.exec();
    qInfo() << "PLUGIN-TEST step: after exec";

    delete job;
    qInfo() << "PLUGIN-TEST step: after delete job";
    delete plugin;
    qInfo() << "PLUGIN-TEST step: after delete plugin";
    qInfo() << "PLUGIN-TEST done";
    return 0;
}
