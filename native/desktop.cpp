#include "desktop.h"
#include <QDBusConnection>
#include <QDBusMessage>
#include <QDBusPendingCallWatcher>
#include <QDBusPendingReply>
#include <QEventLoop>
#include <QTimer>
#include <cmath>
static const auto service=QStringLiteral("org.freedesktop.portal.Desktop"),path=QStringLiteral("/org/freedesktop/portal/desktop"),settings=QStringLiteral("org.freedesktop.portal.Settings"),appearance=QStringLiteral("org.freedesktop.appearance"),scheme=QStringLiteral("color-scheme"),interface=QStringLiteral("org.gnome.desktop.interface"),scaling=QStringLiteral("text-scaling-factor");
Desktop::Desktop(int patience,bool passedOn,double font,QObject *parent):QObject(parent),m_font(font),m_passedOn(passedOn){
 // Without a session bus in the environment there is no portal either. Never start one.
 if(!qEnvironmentVariableIsSet("DBUS_SESSION_BUS_ADDRESS")&&!qEnvironmentVariableIsSet("XDG_RUNTIME_DIR"))return;
 auto bus=QDBusConnection::sessionBus();if(!bus.isConnected())return;
 bus.connect(service,path,settings,QStringLiteral("SettingChanged"),this,SLOT(settingChanged(QString,QString,QDBusVariant)));
 ask(appearance,scheme);ask(interface,scaling);
 QEventLoop wait;QTimer::singleShot(patience,&wait,&QEventLoop::quit);
 connect(this,&Desktop::answered,&wait,[this,&wait]{if(m_open==0)wait.quit();});
 wait.exec(QEventLoop::ExcludeUserInputEvents);
}
void Desktop::ask(const QString &area,const QString &key){
 auto question=QDBusMessage::createMethodCall(service,path,settings,QStringLiteral("Read"));question<<area<<key;++m_open;
 auto *answer=new QDBusPendingCallWatcher(QDBusConnection::sessionBus().asyncCall(question,5000),this);
 connect(answer,&QDBusPendingCallWatcher::finished,this,[this,area,key](QDBusPendingCallWatcher *done){
  const QDBusPendingReply<QDBusVariant> reply=*done;if(!reply.isError())take(area,key,reply.value().variant());done->deleteLater();
  --m_open;emit answered();
 });
}
void Desktop::settingChanged(const QString &area,const QString &key,const QDBusVariant &value){take(area,key,value.variant());}
void Desktop::take(const QString &area,const QString &key,QVariant value){
 // Older portals wrap the answer twice.
 for(int i=0;i<3&&value.canConvert<QDBusVariant>();++i)value=value.value<QDBusVariant>().variant();
 if(area==appearance&&key==scheme){
  bool number=false;const uint next=value.toUInt(&number);
  if(!number||next>2||next==m_scheme)return;
  m_scheme=next;emit changed();
 }else if(area==interface&&key==scaling){
  // Only a real number counts, so that text or a switch is not read as a size.
  if(value.typeId()!=QMetaType::Double)return;
  const double next=value.toDouble();
  if(!std::isfinite(next)||next<=0||next>10||qFuzzyCompare(next,m_factor))return;
  m_factor=next;emit changed();
 }
}
