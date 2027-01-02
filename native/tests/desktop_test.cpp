// The dark or light look and the text size, asked from a made-up desktop portal on a private session bus.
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
 QVariant scheme,size;int late=0;bool refuses=false;int asked=0,askedSize=0;
public slots:
 QDBusVariant Read(const QString &area,const QString &key){
  const bool text=area=="org.gnome.desktop.interface"&&key=="text-scaling-factor";++(text?askedSize:asked);
  if(refuses||(text?!size.isValid():area!="org.freedesktop.appearance"||key!="color-scheme")){sendErrorReply("org.freedesktop.portal.Error.NotFound","none");return {};}
  if(late){setDelayedReply(true);const auto question=message();const auto bus=connection();const auto value=text?size:scheme;QTimer::singleShot(late,this,[=]{bus.send(question.createReply(QVariant::fromValue(QDBusVariant(value))));});return {};}
  return QDBusVariant(text?size:scheme);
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
 void init(){portal.scheme=0u;portal.size=QVariant();portal.late=0;portal.refuses=false;portal.asked=portal.askedSize=0;QVERIFY(bus.registerObject(place,&portal,QDBusConnection::ExportAllSlots|QDBusConnection::ExportAllSignals));QVERIFY(bus.registerService("org.freedesktop.portal.Desktop"));}
 void cleanup(){bus.unregisterService("org.freedesktop.portal.Desktop");bus.unregisterObject(place);}
 void knowsAtTheStart_data(){
  QTest::addColumn<QVariant>("answer");QTest::addColumn<bool>("known");QTest::addColumn<bool>("dark");
  QTest::newRow("dark")<<QVariant(1u)<<true<<true;QTest::newRow("light")<<QVariant(2u)<<true<<false;QTest::newRow("no preference")<<QVariant(0u)<<false<<false;
  QTest::newRow("wrapped twice")<<QVariant::fromValue(QDBusVariant(1u))<<true<<true;QTest::newRow("unknown number")<<QVariant(7u)<<false<<false;QTest::newRow("not a number")<<QVariant("dark")<<false<<false;
 }
 void knowsAtTheStart(){QFETCH(QVariant,answer);QFETCH(bool,known);QFETCH(bool,dark);portal.scheme=answer;Desktop desktop(5000);QCOMPARE(portal.asked,1);QCOMPARE(desktop.known(),known);QCOMPARE(desktop.dark(),dark);}
 void textSize_data(){
  QTest::addColumn<QVariant>("answer");QTest::addColumn<bool>("passedOn");QTest::addColumn<double>("font");QTest::addColumn<double>("becomes");
  QTest::newRow("no such setting")<<QVariant()<<false<<1.0<<1.0;QTest::newRow("usual")<<QVariant(1.0)<<false<<1.0<<1.0;
  QTest::newRow("Large Text in GNOME")<<QVariant(1.25)<<false<<1.0<<1.25;QTest::newRow("wrapped twice")<<QVariant::fromValue(QDBusVariant(1.5))<<false<<1.0<<1.5;
  QTest::newRow("Qt draws it larger already")<<QVariant(1.25)<<true<<1.0<<1.0;QTest::newRow("a larger font")<<QVariant()<<false<<1.4<<1.4;
  QTest::newRow("both")<<QVariant(1.25)<<false<<1.2<<1.5;QTest::newRow("a larger font under X11")<<QVariant(1.25)<<true<<1.2<<1.2;
  QTest::newRow("larger than the screens are made for")<<QVariant(3.0)<<false<<1.0<<2.0;QTest::newRow("smaller")<<QVariant(.5)<<false<<1.0<<1.0;
  QTest::newRow("zero")<<QVariant(0.0)<<false<<1.0<<1.0;QTest::newRow("below zero")<<QVariant(-2.0)<<false<<1.0<<1.0;QTest::newRow("far too large")<<QVariant(1e300)<<false<<1.0<<1.0;
  QTest::newRow("not a number")<<QVariant(qQNaN())<<false<<1.0<<1.0;QTest::newRow("endless")<<QVariant(qInf())<<false<<1.0<<1.0;
  QTest::newRow("text")<<QVariant("1.5")<<false<<1.0<<1.0;QTest::newRow("a switch")<<QVariant(true)<<false<<1.0<<1.0;
 }
 void textSize(){QFETCH(QVariant,answer);QFETCH(bool,passedOn);QFETCH(double,font);QFETCH(double,becomes);portal.scheme=1u;portal.size=answer;Desktop desktop(5000,passedOn,font);QCOMPARE(portal.askedSize,1);QCOMPARE(desktop.textSize(),becomes);QVERIFY(desktop.dark());}
 void followsTextSize(){
  portal.size=1.0;Desktop desktop(5000);QSignalSpy changes(&desktop,&Desktop::changed);
  const auto say=[&](const QString &area,const QVariant &value){emit portal.SettingChanged(area,"text-scaling-factor",QDBusVariant(value));};
  say("org.gnome.desktop.interface",1.25);QTRY_COMPARE(desktop.textSize(),1.25);say("org.gnome.desktop.interface",1.25);say("org.example",2.0);say("org.gnome.desktop.interface","2");say("org.gnome.desktop.interface",qQNaN());
  QTest::qWait(200);QCOMPARE(desktop.textSize(),1.25);QCOMPARE(changes.count(),1);say("org.gnome.desktop.interface",1.0);QTRY_COMPARE(desktop.textSize(),1.0);QVERIFY(!desktop.known());
 }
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
