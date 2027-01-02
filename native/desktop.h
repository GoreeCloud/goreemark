#pragma once
#include <QDBusVariant>
#include <QObject>
// What the desktop asks for: a dark or a light look, and larger text. Qt's own answer for GNOME goes by the name of
// the theme when a program starts, so a dark GNOME desktop is missed. This asks the desktop portal
// once, waits for a short moment only, and follows later changes. Without an answer, Qt's is used.
// Qt passes the larger text of GNOME on under X11, but not under Wayland, so that is asked here too.
class Desktop final:public QObject{
 Q_OBJECT
 Q_PROPERTY(bool known READ known NOTIFY changed)
 Q_PROPERTY(bool dark READ dark NOTIFY changed)
 Q_PROPERTY(double textSize READ textSize NOTIFY changed)
public:
 // passedOn: Qt already draws everything larger. font: how much larger than usual the desktop's own font is.
 explicit Desktop(int patience=250,bool passedOn=false,double font=1,QObject *parent=nullptr);
 bool known()const{return m_scheme==1||m_scheme==2;}
 bool dark()const{return m_scheme==1;}
 // 1 is the usual size and 2 the largest that every screen is made for. Never smaller than usual.
 double textSize()const{return qBound(1.0,(m_passedOn?1.0:m_factor)*m_font,2.0);}
signals:
 void changed();
 void answered();
private slots:
 void settingChanged(const QString &area,const QString &key,const QDBusVariant &value);
private:
 void ask(const QString &area,const QString &key);
 void take(const QString &area,const QString &key,QVariant value);
 uint m_scheme=0; // 1 is dark, 2 is light, 0 is no preference.
 double m_factor=1,m_font;
 bool m_passedOn;
 int m_open=0; // Questions without an answer yet.
};
