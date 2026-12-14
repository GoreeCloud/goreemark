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
 const auto args=app.arguments();
 const bool viewer=args.size()>=4&&args[2].startsWith("viewer-");
 if((!viewer&&args.size()!=4)||(viewer&&args.size()!=4&&args.size()!=6)){
  std::fputs("usage: goreemark-form-host ABSOLUTE_ENGINE ABSOLUTE_DOCUMENT FORM_INDEX | ABSOLUTE_ENGINE viewer-host|viewer-package-host ABSOLUTE_DOCUMENT | ABSOLUTE_ENGINE viewer-auth-host ABSOLUTE_PACKAGE SIGNATURE TRUSTED_PUBLIC_KEY\n",stderr);return 2;
 }
 QQuickStyle::setStyle("Basic");
 Controller controller;
 QQmlApplicationEngine engine;
 engine.rootContext()->setContextProperty("formController",&controller);
 engine.rootContext()->setContextProperty("viewerMode",viewer);
 engine.load(QUrl(QStringLiteral("qrc:/qml/Main.qml")));
 if(engine.rootObjects().isEmpty())return 1;
 if(viewer)controller.startViewer(args[1],args.mid(2));else controller.start(args[1],args[2],args[3]);
 return app.exec();
}
