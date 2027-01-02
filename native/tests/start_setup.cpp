#include "controller.h"
#include "editorcontroller.h"
#include "launcher.h"
#include <QtQuickTest/quicktest.h>
#include <QIcon>
#include <QImage>
#include <QQmlContext>
#include <QQmlEngine>
#include <QQuickStyle>
#include <QTemporaryDir>
class Setup:public QObject{
 Q_OBJECT
public:
 // A fresh launcher for each case, built like the ones in main.cpp and editor_main.cpp.
 Q_INVOKABLE QObject *launcher(bool editor,const QString &engine){
  auto *made=editor
   ?new Launcher(engine,{".gmd"},"openedSource",[](const QString &binary,const QString &document,QObject *parent)->QObject *{
     auto *c=new EditorController(parent);c->start(binary,document);return c;},this)
   :new Launcher(engine,{".gmd",".gmdx"},"ready",[](const QString &binary,const QString &document,QObject *parent)->QObject *{
     auto *c=new Controller(parent);c->startViewer(binary,{document.endsWith(".gmdx",Qt::CaseInsensitive)?"viewer-package-host":"viewer-host",document});return c;},this);
  if(editor)made->setCreateNew([](const QString &binary,QObject *parent)->QObject *{
   auto *c=new EditorController(parent);c->startNew(binary);return c;});
  return made;
 }
 Q_INVOKABLE QString windowIconColor(double x,double y){
  const auto image=QGuiApplication::windowIcon().pixmap(128,128).toImage();
  return image.isNull()?QString():image.pixelColor(int(x*image.width()/128),int(y*image.width()/128)).name();
 }
 Q_INVOKABLE bool passedOn(const QString &platform){return textPassedOn(platform);}
 Q_INVOKABLE double share(double points,const QString &desktop){return fontShare(points,desktop);}
 Q_INVOKABLE QString desktopEntry(){return QGuiApplication::desktopFileName();}
private:
 QTemporaryDir own;
public slots:
 void applicationAvailable(){QQuickStyle::setStyle("Basic");applyIdentity(*qGuiApp,"GoreeMark Editor","com.goreecloud.goreemark.editor");}
 void qmlEngineAvailable(QQmlEngine *engine){
  // Tests never touch the texts and settings of the person who runs them.
  const auto given=qEnvironmentVariable("GMD_DATA");const auto place=given.isEmpty()?own.path():given;
  qputenv("XDG_DATA_HOME",place.toUtf8());qputenv("XDG_CONFIG_HOME",(place+"/config").toUtf8());
  engine->rootContext()->setContextProperty("setup",this);
  engine->rootContext()->setContextProperty("enginePath",qEnvironmentVariable("GMD_ENGINE"));
  engine->rootContext()->setContextProperty("slowEnginePath",qEnvironmentVariable("GMD_SLOW_ENGINE"));
  engine->rootContext()->setContextProperty("fullEnginePath",qEnvironmentVariable("GMD_FULL_ENGINE"));
  engine->rootContext()->setContextProperty("changedEnginePath",qEnvironmentVariable("GMD_CHANGED_ENGINE"));
  engine->rootContext()->setContextProperty("fixtures",QUrl::fromLocalFile(qEnvironmentVariable("GMD_FIXTURES")+"/"));
  engine->rootContext()->setContextProperty("evidenceDirectory",qEnvironmentVariable("GMD_EVIDENCE"));
  // Main.qml reads these the way main.cpp gives them.
  engine->rootContext()->setContextProperty("viewerMode",true);
  engine->rootContext()->setContextProperty("formController",static_cast<QObject *>(nullptr));
  engine->rootContext()->setContextProperty("launcher",static_cast<QObject *>(nullptr));
 }
};
QUICK_TEST_MAIN_WITH_SETUP(gmd_start,Setup)
#include "start_setup.moc"
