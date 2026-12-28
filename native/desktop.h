#pragma once
#include <QDBusVariant>
#include <QObject>
// What the desktop asks for: a dark or a light look. Qt's own answer for GNOME goes by the name of
// the theme when a program starts, so a dark GNOME desktop is missed. This asks the desktop portal
// once, waits for a short moment only, and follows later changes. Without an answer, Qt's is used.
class Desktop final:public QObject{
 Q_OBJECT
 Q_PROPERTY(bool known READ known NOTIFY changed)
 Q_PROPERTY(bool dark READ dark NOTIFY changed)
public:
 explicit Desktop(int patience=250,QObject *parent=nullptr);
 bool known()const{return m_scheme==1||m_scheme==2;}
 bool dark()const{return m_scheme==1;}
signals:
 void changed();
private slots:
 void settingChanged(const QString &area,const QString &key,const QDBusVariant &value);
private:
 void take(QVariant value);
 uint m_scheme=0; // 1 is dark, 2 is light, 0 is no preference.
};
