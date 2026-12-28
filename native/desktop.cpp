#include "desktop.h"
#include <QDBusConnection>
#include <QDBusMessage>
#include <QDBusPendingCallWatcher>
#include <QDBusPendingReply>
#include <QEventLoop>
#include <QTimer>
static const auto service=QStringLiteral("org.freedesktop.portal.Desktop"),path=QStringLiteral("/org/freedesktop/portal/desktop"),settings=QStringLiteral("org.freedesktop.portal.Settings"),appearance=QStringLiteral("org.freedesktop.appearance"),scheme=QStringLiteral("color-scheme");
Desktop::Desktop(int patience,QObject *parent):QObject(parent){
 // Without a session bus in the environment there is no portal either. Never start one.
 if(!qEnvironmentVariableIsSet("DBUS_SESSION_BUS_ADDRESS")&&!qEnvironmentVariableIsSet("XDG_RUNTIME_DIR"))return;
 auto bus=QDBusConnection::sessionBus();if(!bus.isConnected())return;
 bus.connect(service,path,settings,QStringLiteral("SettingChanged"),this,SLOT(settingChanged(QString,QString,QDBusVariant)));
 auto question=QDBusMessage::createMethodCall(service,path,settings,QStringLiteral("Read"));question<<appearance<<scheme;
 auto *answer=new QDBusPendingCallWatcher(bus.asyncCall(question,5000),this);
 QEventLoop wait;QTimer::singleShot(patience,&wait,&QEventLoop::quit);
 connect(answer,&QDBusPendingCallWatcher::finished,this,[this](QDBusPendingCallWatcher *done){
  const QDBusPendingReply<QDBusVariant> reply=*done;if(!reply.isError())take(reply.value().variant());done->deleteLater();
 });
 connect(answer,&QDBusPendingCallWatcher::finished,&wait,&QEventLoop::quit);
 wait.exec(QEventLoop::ExcludeUserInputEvents);
}
void Desktop::settingChanged(const QString &area,const QString &key,const QDBusVariant &value){if(area==appearance&&key==scheme)take(value.variant());}
void Desktop::take(QVariant value){
 // Older portals wrap the answer twice.
 for(int i=0;i<3&&value.canConvert<QDBusVariant>();++i)value=value.value<QDBusVariant>().variant();
 bool number=false;const uint next=value.toUInt(&number);
 if(!number||next>2||next==m_scheme)return;
 m_scheme=next;emit changed();
}
