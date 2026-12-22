#include "editorcontroller.h"
#include <QGuiApplication>
#include <QQmlApplicationEngine>
#include <QQmlContext>
#include <QQuickStyle>
int main(int argc,char **argv){
 QGuiApplication app(argc,argv);app.setApplicationName("GoreeMark Editor");
 if(app.arguments().size()!=3)return 2;
 QQuickStyle::setStyle("Basic");
 EditorController controller;
 QQmlApplicationEngine engine;engine.setInitialProperties({{"controller",QVariant::fromValue(&controller)}});
 engine.load(QUrl("qrc:/qml/EditorMain.qml"));
 if(engine.rootObjects().isEmpty())return 1;
 controller.start(app.arguments()[1],app.arguments()[2]);
 return app.exec();
}
