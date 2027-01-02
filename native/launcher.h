#pragma once
#include <QGuiApplication>
#include <QObject>
#include <QPointer>
#include <QUrl>
#include <functional>

// The approved icon and the desktop entry name, for the window and the task bar.
void applyIdentity(QGuiApplication &app,const QString &name,const QString &desktopEntry);
// Under X11, Qt itself draws everything larger when the desktop asks for larger text.
bool textPassedOn(const QString &platform);
// How much larger than usual a font is, for desktops such as KDE that have no other setting. Never below 1.
double fontShare(double points,const QString &desktop);

// Opens a document that a person chose. The controller appears only after the engine
// admitted the document, so a refused file leaves the start screen usable.
class Launcher final:public QObject{
 Q_OBJECT
 Q_PROPERTY(QObject *controller READ controller NOTIFY changed)
 Q_PROPERTY(bool busy READ busy NOTIFY changed)
 Q_PROPERTY(QString problem READ problem NOTIFY changed)
 Q_PROPERTY(bool canCreate READ canCreate CONSTANT)
public:
 using Create=std::function<QObject *(const QString &engine,const QString &document,QObject *parent)>;
 using CreateNew=std::function<QObject *(const QString &engine,QObject *parent)>;
 // openedProperty is the bool property of the controller that turns true when the document is admitted.
 Launcher(const QString &engine,const QStringList &suffixes,const char *openedProperty,Create create,QObject *parent=nullptr);
 // Only the engine installed in the same directory as the program. Never one found through PATH.
 static QString installedEngine();
 QObject *controller()const{return m_opened;}
 bool busy()const{return !m_pending.isNull();}
 QString problem()const{return m_problem;}
 void openPath(const QString &path);
 Q_INVOKABLE void open(const QUrl &url);
 // Only for a program that can write. Set it before the window loads.
 void setCreateNew(CreateNew create){m_createNew=std::move(create);}
 bool canCreate()const{return bool(m_createNew);}
 Q_INVOKABLE void createNew();
 Q_INVOKABLE void dismiss(){m_problem.clear();emit changed();}
signals:
 void changed();
private slots:
 void check();
private:
 bool engineReady();
 void wait(QObject *created);
 void refuse(const QString &why);
 QString m_engine;
 QStringList m_suffixes;
 QByteArray m_openedProperty;
 Create m_create;
 CreateNew m_createNew;
 QPointer<QObject> m_pending,m_opened;
 QString m_name,m_problem;
};
