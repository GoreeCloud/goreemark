#include "desktop.h"
#include "editorcontroller.h"
#include "launcher.h"
#include <QFont>
#include <QGuiApplication>
#include <QQmlApplicationEngine>
#include <QQmlContext>
#include <QQuickStyle>
#include <cstdio>
int main(int argc,char **argv){
 QGuiApplication app(argc,argv);applyIdentity(app,"GoreeMark Editor","com.goreecloud.goreemark.editor");
 const auto args=app.arguments();
 if(args.size()>3){std::fputs("usage: goreemark-editor [DOCUMENT] | ABSOLUTE_ENGINE ABSOLUTE_DOCUMENT\n",stderr);return 2;}
 // From the application menu there is no document yet, or only a document.
 const bool chosen=args.size()<3;
 QQuickStyle::setStyle("Basic");
 Desktop desktop(250,textPassedOn(app.platformName()),fontShare(app.font().pointSizeF(),qEnvironmentVariable("XDG_CURRENT_DESKTOP")));
 EditorController controller;
 Launcher launcher(Launcher::installedEngine(),{".gmd"},"openedSource",[](const QString &binary,const QString &document,QObject *parent)->QObject *{
  auto *created=new EditorController(parent);created->start(binary,document);return created;
 });
 launcher.setCreateNew([](const QString &binary,QObject *parent)->QObject *{
  auto *created=new EditorController(parent);created->startNew(binary);return created;
 });
 QQmlApplicationEngine engine;
 if(chosen)engine.setInitialProperties({{"desktop",QVariant::fromValue(&desktop)},{"launcher",QVariant::fromValue(&launcher)}});
 else engine.setInitialProperties({{"desktop",QVariant::fromValue(&desktop)},{"controller",QVariant::fromValue(&controller)}});
 engine.load(QUrl("qrc:/qml/EditorMain.qml"));
 if(engine.rootObjects().isEmpty())return 1;
 if(!chosen)controller.start(args[1],args[2]);else if(args.size()==2)launcher.openPath(args[1]);
 return app.exec();
}
