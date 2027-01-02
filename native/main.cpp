#include "controller.h"
#include "desktop.h"
#include "launcher.h"
#include <QFont>
#include <QGuiApplication>
#include <QQmlApplicationEngine>
#include <QQmlContext>
#include <QQuickStyle>
#include <QFileInfo>
#include <cstdio>
int main(int argc,char **argv){
 QGuiApplication app(argc,argv);
 applyIdentity(app,"GoreeMark Viewer","com.goreecloud.goreemark.viewer");
 const auto args=app.arguments();
 // From the application menu there is no document yet, or only a document.
 const bool chosen=args.size()<=2;
 const bool viewer=chosen||(args.size()>=3&&args[2].startsWith("viewer-"));
 const auto mode=viewer&&!chosen?args[2]:QString();
 const int expected=mode=="viewer-decrypt-auth-host"?7:mode=="viewer-auth-host"?6:mode=="viewer-decrypt-host"?5:(mode=="viewer-host"||mode=="viewer-package-host"||!viewer)?4:0;
 if(!chosen&&args.size()!=expected){
  std::fputs("usage: goreemark-form-host [DOCUMENT] | ABSOLUTE_ENGINE ABSOLUTE_DOCUMENT FORM_INDEX | ABSOLUTE_ENGINE viewer-host|viewer-package-host ABSOLUTE_DOCUMENT | ABSOLUTE_ENGINE viewer-auth-host ABSOLUTE_PACKAGE SIGNATURE TRUSTED_PUBLIC_KEY | viewer-decrypt-host PACKAGE IDENTITY | viewer-decrypt-auth-host PACKAGE IDENTITY SIGNATURE TRUSTED_PUBLIC_KEY\n",stderr);return 2;
 }
 QQuickStyle::setStyle("Basic");
 Desktop desktop(250,textPassedOn(app.platformName()),fontShare(app.font().pointSizeF(),qEnvironmentVariable("XDG_CURRENT_DESKTOP")));
 Controller controller;
 Launcher launcher(Launcher::installedEngine(),{".gmd",".gmdx"},"ready",[](const QString &binary,const QString &document,QObject *parent)->QObject *{
  auto *created=new Controller(parent);
  created->startViewer(binary,{document.endsWith(".gmdx",Qt::CaseInsensitive)?"viewer-package-host":"viewer-host",document});
  return created;
 });
 QQmlApplicationEngine engine;
 engine.rootContext()->setContextProperty("formController",&controller);
 engine.rootContext()->setContextProperty("viewerMode",viewer);
 engine.rootContext()->setContextProperty("launcher",chosen?&launcher:nullptr);
 engine.setInitialProperties({{"desktop",QVariant::fromValue(&desktop)}});
 engine.load(QUrl(QStringLiteral("qrc:/qml/Main.qml")));
 if(engine.rootObjects().isEmpty())return 1;
 if(chosen){if(args.size()==2)launcher.openPath(args[1]);}
 else if(viewer)controller.startViewer(args[1],args.mid(2));else controller.start(args[1],args[2],args[3]);
 return app.exec();
}
