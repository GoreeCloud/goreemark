#pragma once
#include <QGuiApplication>
#include <QObject>
#include <QPointer>
#include <QUrl>
#include <functional>

// The approved icon and the desktop entry name, for the window and the task bar.
void applyIdentity(QGuiApplication &app,const QString &name,const QString &desktopEntry);

// Opens a document that a person chose. The controller appears only after the engine
// admitted the document, so a refused file leaves the start screen usable.
class Launcher final:public QObject{
 Q_OBJECT
 Q_PROPERTY(QObject *controller READ controller NOTIFY changed)
 Q_PROPERTY(bool busy READ busy NOTIFY changed)
 Q_PROPERTY(QString problem READ problem NOTIFY changed)
public:
 using Create=std::function<QObject *(const QString &engine,const QString &document,QObject *parent)>;
 // openedProperty is the bool property of the controller that turns true when the document is admitted.
 Launcher(const QString &engine,const QStringList &suffixes,const char *openedProperty,Create create,QObject *parent=nullptr);
 // Only the engine installed in the same directory as the program. Never one found through PATH.
 static QString installedEngine();
 QObject *controller()const{return m_opened;}
 bool busy()const{return !m_pending.isNull();}
 QString problem()const{return m_problem;}
 void openPath(const QString &path);
 Q_INVOKABLE void open(const QUrl &url);
 Q_INVOKABLE void dismiss(){m_problem.clear();emit changed();}
signals:
 void changed();
private slots:
 void check();
private:
 void refuse(const QString &why);
 QString m_engine;
 QStringList m_suffixes;
 QByteArray m_openedProperty;
 Create m_create;
 QPointer<QObject> m_pending,m_opened;
 QString m_name,m_problem;
};
