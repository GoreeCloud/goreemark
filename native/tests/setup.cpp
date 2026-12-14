#include "controller.h"
#include <QtQuickTest/quicktest.h>
#include <QQmlEngine>
#include <QQmlContext>
#include <QQuickStyle>
class Setup : public QObject {
 Q_OBJECT
public slots:
 void applicationAvailable(){QQuickStyle::setStyle("Basic");}
 void qmlEngineAvailable(QQmlEngine *engine){
  auto *c=new Controller(engine);
  engine->rootContext()->setContextProperty("formController",c);
  engine->rootContext()->setContextProperty("evidenceDirectory",qEnvironmentVariable("GMD_EVIDENCE"));
  const auto mode=qEnvironmentVariable("GMD_VIEWER_MODE");
  if(mode.isEmpty())c->start(qEnvironmentVariable("GMD_ENGINE"),qEnvironmentVariable("GMD_DOCUMENT"),QStringLiteral("1"));
  else {
   QStringList args{mode,qEnvironmentVariable("GMD_DOCUMENT")};
   if(mode=="viewer-decrypt-host"||mode=="viewer-decrypt-auth-host")args<<qEnvironmentVariable("GMD_IDENTITY");
   if(mode=="viewer-auth-host"||mode=="viewer-decrypt-auth-host")args<<qEnvironmentVariable("GMD_SIGNATURE")<<qEnvironmentVariable("GMD_PUBLIC_KEY");
   c->startViewer(qEnvironmentVariable("GMD_ENGINE"),args);
  }
 }
};
QUICK_TEST_MAIN_WITH_SETUP(gmd_native,Setup)
#include "setup.moc"
