#include "editorcontroller.h"
#include <QtQuickTest/quicktest.h>
#include <QQmlEngine>
#include <QQmlContext>
#include <QQuickStyle>
#include <QTemporaryDir>
class Setup:public QObject{
 Q_OBJECT
public:
 Q_INVOKABLE bool pulseCheckpoint(){auto *timer=controller?controller->findChild<QTimer*>("automaticCheckpointTimer"):nullptr;return timer&&QMetaObject::invokeMethod(timer,"timeout",Qt::DirectConnection);}
private:
 EditorController *controller=nullptr;
 QTemporaryDir own;
public slots:
 void applicationAvailable(){QQuickStyle::setStyle("Basic");}
 void qmlEngineAvailable(QQmlEngine *engine){
  // Tests never touch the texts and settings of the person who runs them.
  const auto given=qEnvironmentVariable("GMD_DATA");const auto place=given.isEmpty()?own.path():given;
  qputenv("XDG_DATA_HOME",place.toUtf8());qputenv("XDG_CONFIG_HOME",(place+"/config").toUtf8());
  auto *c=new EditorController(engine);controller=c;
  engine->rootContext()->setContextProperty("checkpointTest",this);
  engine->rootContext()->setContextProperty("autoDirectory",qEnvironmentVariable("GMD_AUTO_DIRECTORY"));
  engine->rootContext()->setContextProperty("autoFailureDirectory",qEnvironmentVariable("GMD_AUTO_FAILURE_DIRECTORY"));
  engine->rootContext()->setContextProperty("editorController",c);
  engine->rootContext()->setContextProperty("copyPath",qEnvironmentVariable("GMD_COPY"));
  engine->rootContext()->setContextProperty("recoveryPath",qEnvironmentVariable("GMD_RECOVERY"));
  engine->rootContext()->setContextProperty("wrongRecoveryPath",qEnvironmentVariable("GMD_WRONG_RECOVERY"));
  for(const auto &name:{"GMD_ENCRYPTED_RECOVERY","GMD_RECIPIENT","GMD_IDENTITY","GMD_WRONG_IDENTITY","GMD_BAD_ENCRYPTED","GMD_WRONG_ENCRYPTED"})engine->rootContext()->setContextProperty(QString::fromLatin1(name),qEnvironmentVariable(name));
  engine->rootContext()->setContextProperty("snapshotPath",qEnvironmentVariable("GMD_SNAPSHOT"));
  for(const auto &name:{"GMD_HISTORY_LEFT","GMD_HISTORY_RIGHT","GMD_HISTORY_RESTORE","GMD_HISTORY_BAD","GMD_HISTORY_BIG"})engine->rootContext()->setContextProperty(QString::fromLatin1(name),qEnvironmentVariable(name));
  for(const auto &name:{"GMD_PRIVATE_LEFT","GMD_PRIVATE_RIGHT","GMD_PRIVATE_SNAPSHOT","GMD_PRIVATE_EXPORT","GMD_OTHER_IDENTITY","GMD_DOCUMENT_ID","GMD_SIGNED_RECORD","GMD_SIGNED_OTHER","GMD_SIGNATURE","GMD_TRUSTED_KEY","GMD_WRONG_KEY","GMD_CONFUSED_SIGNATURE","GMD_CHAIN","GMD_OTHER_KEY","GMD_ID_DIRECTORY"})engine->rootContext()->setContextProperty(QString::fromLatin1(name),qEnvironmentVariable(name));
  for(const auto &name:{"GMD_TXN_RECEIPT","GMD_TXN_BAD","GMD_TXN_COPY","GMD_TXN_STAGE","GMD_TXN_POST"})engine->rootContext()->setContextProperty(QString::fromLatin1(name),qEnvironmentVariable(name));
  for(const auto &name:{"GMD_SAVE_CASE","GMD_SAVE_DELETE","GMD_COPY_FAILURE"})engine->rootContext()->setContextProperty(QString::fromLatin1(name),qEnvironmentVariable(name));
  for(const auto &name:{"GMD_CAT_LEFT","GMD_CAT_RIGHT","GMD_CAT_NEW","GMD_CAT_MISSING","GMD_CAT_BAD"})engine->rootContext()->setContextProperty(QString::fromLatin1(name),qEnvironmentVariable(name));
  for(const auto &name:{"GMD_ECAT_A","GMD_ECAT_Z","GMD_ECAT_PLAIN","GMD_ECAT_NEW","GMD_ECAT_MISSING","GMD_ECAT_BAD","GMD_ECAT_CONFUSED","GMD_ECAT_VANISH","GMD_ECAT_RECORD_KEY","GMD_ECAT_KEY","GMD_ECAT_OPEN_KEY","GMD_ECAT_RECIPIENT"})engine->rootContext()->setContextProperty(QString::fromLatin1(name),qEnvironmentVariable(name));
  c->start(qEnvironmentVariable("GMD_ENGINE"),qEnvironmentVariable("GMD_DOCUMENT"));
 }
};
QUICK_TEST_MAIN_WITH_SETUP(gmd_editor,Setup)
#include "editor_setup.moc"
