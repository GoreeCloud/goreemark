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
  c->start(qEnvironmentVariable("GMD_ENGINE"),qEnvironmentVariable("GMD_DOCUMENT"),QStringLiteral("1"));
 }
};
QUICK_TEST_MAIN_WITH_SETUP(gmd_native,Setup)
#include "setup.moc"
