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
 const bool viewer=args.size()>=3&&args[2].startsWith("viewer-");
 const auto mode=viewer?args[2]:QString();
 const int expected=mode=="viewer-decrypt-auth-host"?7:mode=="viewer-auth-host"?6:mode=="viewer-decrypt-host"?5:(mode=="viewer-host"||mode=="viewer-package-host"||!viewer)?4:0;
 if(args.size()!=expected){
  std::fputs("usage: goreemark-form-host ABSOLUTE_ENGINE ABSOLUTE_DOCUMENT FORM_INDEX | ABSOLUTE_ENGINE viewer-host|viewer-package-host ABSOLUTE_DOCUMENT | ABSOLUTE_ENGINE viewer-auth-host ABSOLUTE_PACKAGE SIGNATURE TRUSTED_PUBLIC_KEY | viewer-decrypt-host PACKAGE IDENTITY | viewer-decrypt-auth-host PACKAGE IDENTITY SIGNATURE TRUSTED_PUBLIC_KEY\n",stderr);return 2;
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
