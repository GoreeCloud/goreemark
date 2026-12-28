// The dark or light look, asked from a made-up desktop portal on a private session bus.
#include "desktop.h"
#include <QDBusConnection>
#include <QDBusContext>
#include <QDBusMessage>
#include <QElapsedTimer>
#include <QSignalSpy>
#include <QTimer>
#include <QtTest>
class Portal:public QObject,protected QDBusContext{
 Q_OBJECT
 Q_CLASSINFO("D-Bus Interface","org.freedesktop.portal.Settings")
public:
 QVariant scheme;int late=0;bool refuses=false;int asked=0;
public slots:
 QDBusVariant Read(const QString &area,const QString &key){
  ++asked;if(refuses||area!="org.freedesktop.appearance"||key!="color-scheme"){sendErrorReply("org.freedesktop.portal.Error.NotFound","none");return {};}
  if(late){setDelayedReply(true);const auto question=message();const auto bus=connection();const auto value=scheme;QTimer::singleShot(late,this,[=]{bus.send(question.createReply(QVariant::fromValue(QDBusVariant(value))));});return {};}
  return QDBusVariant(scheme);
 }
signals:
 void SettingChanged(const QString &area,const QString &key,const QDBusVariant &value);
};
class DesktopTest:public QObject{
 Q_OBJECT
 QDBusConnection bus{QDBusConnection::connectToBus(QDBusConnection::SessionBus,"portal")};
 Portal portal;
 static constexpr const char *place="/org/freedesktop/portal/desktop";
private slots:
 void initTestCase(){QVERIFY(bus.isConnected());}
 void init(){portal.scheme=0u;portal.late=0;portal.refuses=false;portal.asked=0;QVERIFY(bus.registerObject(place,&portal,QDBusConnection::ExportAllSlots|QDBusConnection::ExportAllSignals));QVERIFY(bus.registerService("org.freedesktop.portal.Desktop"));}
 void cleanup(){bus.unregisterService("org.freedesktop.portal.Desktop");bus.unregisterObject(place);}
 void knowsAtTheStart_data(){
  QTest::addColumn<QVariant>("answer");QTest::addColumn<bool>("known");QTest::addColumn<bool>("dark");
  QTest::newRow("dark")<<QVariant(1u)<<true<<true;QTest::newRow("light")<<QVariant(2u)<<true<<false;QTest::newRow("no preference")<<QVariant(0u)<<false<<false;
  QTest::newRow("wrapped twice")<<QVariant::fromValue(QDBusVariant(1u))<<true<<true;QTest::newRow("unknown number")<<QVariant(7u)<<false<<false;QTest::newRow("not a number")<<QVariant("dark")<<false<<false;
 }
 void knowsAtTheStart(){QFETCH(QVariant,answer);QFETCH(bool,known);QFETCH(bool,dark);portal.scheme=answer;Desktop desktop(5000);QCOMPARE(portal.asked,1);QCOMPARE(desktop.known(),known);QCOMPARE(desktop.dark(),dark);}
 void followsChanges(){
  Desktop desktop(5000);QSignalSpy changes(&desktop,&Desktop::changed);
  const auto say=[&](const QString &area,uint value){emit portal.SettingChanged(area,"color-scheme",QDBusVariant(value));};
  say("org.freedesktop.appearance",1);QTRY_VERIFY(desktop.dark());say("org.freedesktop.appearance",2);QTRY_VERIFY(desktop.known()&&!desktop.dark());
  say("org.freedesktop.appearance",0);QTRY_VERIFY(!desktop.known());QCOMPARE(changes.count(),3);
  say("org.example",1);say("org.freedesktop.appearance",9);QTest::qWait(200);QVERIFY(!desktop.known());QCOMPARE(changes.count(),3);
 }
 void neverWaitsLong(){
  portal.scheme=1u;portal.late=1500;QElapsedTimer clock;clock.start();Desktop desktop(100);QVERIFY(clock.elapsed()<1200);QVERIFY(!desktop.known());QTRY_VERIFY_WITH_TIMEOUT(desktop.dark(),5000);
 }
 void withoutAnAnswer(){
  portal.refuses=true;{Desktop desktop(5000);QVERIFY(!desktop.known());}
  cleanup();QElapsedTimer clock;clock.start();Desktop none(5000);QVERIFY(clock.elapsed()<4000);QVERIFY(!none.known());
 }
};
QTEST_GUILESS_MAIN(DesktopTest)
#include "desktop_test.moc"
