#include "editorcontroller.h"
#include <QtQuickTest/quicktest.h>
#include <QQmlEngine>
#include <QQmlContext>
#include <QQuickStyle>
class Setup:public QObject{
 Q_OBJECT
public slots:
 void applicationAvailable(){QQuickStyle::setStyle("Basic");}
 void qmlEngineAvailable(QQmlEngine *engine){
  auto *c=new EditorController(engine);
  engine->rootContext()->setContextProperty("editorController",c);
  engine->rootContext()->setContextProperty("copyPath",qEnvironmentVariable("GMD_COPY"));
  engine->rootContext()->setContextProperty("recoveryPath",qEnvironmentVariable("GMD_RECOVERY"));
  engine->rootContext()->setContextProperty("wrongRecoveryPath",qEnvironmentVariable("GMD_WRONG_RECOVERY"));
  for(const auto &name:{"GMD_ENCRYPTED_RECOVERY","GMD_RECIPIENT","GMD_IDENTITY","GMD_WRONG_IDENTITY","GMD_BAD_ENCRYPTED","GMD_WRONG_ENCRYPTED"})engine->rootContext()->setContextProperty(QString::fromLatin1(name),qEnvironmentVariable(name));
  c->start(qEnvironmentVariable("GMD_ENGINE"),qEnvironmentVariable("GMD_DOCUMENT"));
 }
};
QUICK_TEST_MAIN_WITH_SETUP(gmd_editor,Setup)
#include "editor_setup.moc"
