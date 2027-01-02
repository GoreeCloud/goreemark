#include "launcher.h"
#include <QCoreApplication>
#include <QFileInfo>
#include <QIcon>

void applyIdentity(QGuiApplication &app,const QString &name,const QString &desktopEntry){
 app.setApplicationName(name);
 // Wayland takes the icon from the desktop entry with this name, X11 from the window.
 app.setDesktopFileName(desktopEntry);
 app.setWindowIcon(QIcon(QStringLiteral(":/goreemark/com.goreecloud.goreemark.svg")));
}
bool textPassedOn(const QString &platform){return platform==QStringLiteral("xcb");}
double fontShare(double points,const QString &desktop){
 const double usual=desktop.split(':').contains(QStringLiteral("KDE"),Qt::CaseInsensitive)?10:11;
 return points>usual?points/usual:1;
}
Launcher::Launcher(const QString &engine,const QStringList &suffixes,const char *openedProperty,Create create,QObject *parent)
 :QObject(parent),m_engine(engine),m_suffixes(suffixes),m_openedProperty(openedProperty),m_create(std::move(create)){}
QString Launcher::installedEngine(){return QCoreApplication::applicationDirPath()+QStringLiteral("/goreemark");}
void Launcher::open(const QUrl &url){
 if(!url.isLocalFile()||!url.host().isEmpty()||url.hasQuery()||url.hasFragment()){
  if(!m_pending&&!m_opened)refuse(QStringLiteral("Choose a file on this computer."));
  return;
 }
 openPath(url.toLocalFile());
}
void Launcher::openPath(const QString &path){
 if(m_pending||m_opened)return;
 const QFileInfo file(path);
 m_name=file.fileName();
 if(!engineReady())return;
 if(file.isSymLink()){refuse(QStringLiteral("“%1” is a link to another file. Choose the file itself.").arg(m_name));return;}
 if(!file.isFile()){refuse(QStringLiteral("“%1” is not there or is not a file.").arg(m_name));return;}
 if(m_name.endsWith(QStringLiteral(".age"),Qt::CaseInsensitive)){refuse(QStringLiteral("“%1” is encrypted. Encrypted files cannot be opened from this screen yet.").arg(m_name));return;}
 bool known=false;
 for(const auto &suffix:m_suffixes)known=known||m_name.endsWith(suffix,Qt::CaseInsensitive);
 if(!known){refuse(QStringLiteral("“%1” cannot be opened here. Choose a file that ends in %2.").arg(m_name,m_suffixes.join(QStringLiteral(" or "))));return;}
 wait(m_create(m_engine,file.absoluteFilePath(),this));
}
void Launcher::createNew(){
 if(m_pending||m_opened||!m_createNew)return;
 m_name.clear();
 if(engineReady())wait(m_createNew(m_engine,this));
}
bool Launcher::engineReady(){
 const QFileInfo engine(m_engine);
 if(engine.isFile()&&engine.isExecutable())return true;
 refuse(QStringLiteral("The GoreeMark engine is missing. It must be in the same folder as this program."));
 return false;
}
void Launcher::wait(QObject *created){
 m_problem.clear();
 m_pending=created;
 connect(m_pending,SIGNAL(changed()),this,SLOT(check()));
 emit changed();
 check();
}
void Launcher::check(){
 if(!m_pending)return;
 if(m_pending->property(m_openedProperty.constData()).toBool()){
  m_pending->disconnect(this);
  m_opened=m_pending;m_pending.clear();emit changed();return;
 }
 const auto error=m_pending->property("error").toString();
 if(error.isEmpty())return;
 m_pending->disconnect(this);m_pending->deleteLater();m_pending.clear();
 if(m_name.isEmpty()){refuse(QStringLiteral("A new document could not be started. Try again."));return;}
 refuse((error.contains(QStringLiteral("took too long"))?QStringLiteral("“%1” took too long to open. Try again.")
  :QStringLiteral("“%1” could not be opened. It may be damaged or not a GoreeMark document.")).arg(m_name));
}
void Launcher::refuse(const QString &why){m_problem=why;emit changed();}
