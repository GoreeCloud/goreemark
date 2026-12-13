#include "controller.h"
#include <QGuiApplication>
#include <QQmlApplicationEngine>
#include <QQmlContext>
#include <QQuickStyle>
#include <QFileInfo>
#include <cstdio>
int main(int argc,char **argv){
 QGuiApplication app(argc,argv);
 app.setApplicationName("GoreeMark Form Host");
 if(app.arguments().size()!=4){
  std::fputs("usage: goreemark-form-host ABSOLUTE_ENGINE ABSOLUTE_DOCUMENT FORM_INDEX\n",stderr);return 2;
 }
 QQuickStyle::setStyle("Basic");
 Controller controller;
 QQmlApplicationEngine engine;
 engine.rootContext()->setContextProperty("formController",&controller);
 engine.load(QUrl(QStringLiteral("qrc:/qml/Main.qml")));
 if(engine.rootObjects().isEmpty())return 1;
 controller.start(app.arguments()[1],app.arguments()[2],app.arguments()[3]);
 return app.exec();
}
