#pragma once
#include <QObject>
#include <QProcess>
#include <QTimer>
#include <QVariantMap>
#include <QUrl>
class EditorController final:public QObject{
 Q_OBJECT
 Q_PROPERTY(QString source READ source NOTIFY opened)
 Q_PROPERTY(QVariantMap documentModel READ documentModel NOTIFY changed)
 Q_PROPERTY(QString error READ error NOTIFY changed)
 Q_PROPERTY(QString trust READ trust CONSTANT)
 Q_PROPERTY(int selected READ selected CONSTANT)
 Q_PROPERTY(bool ready READ ready CONSTANT)
 Q_PROPERTY(bool busy READ busy NOTIFY changed)
 Q_PROPERTY(bool openedSource READ openedSource NOTIFY opened)
 Q_PROPERTY(bool valid READ valid NOTIFY changed)
 Q_PROPERTY(QString status READ status NOTIFY changed)
public:
 explicit EditorController(QObject *parent=nullptr);
 ~EditorController() override;
 void start(const QString &engine,const QString &path);
 QString source()const{return initial;}
 QVariantMap documentModel()const{return model;}
 QString error()const{return failure;}
 QString trust()const{return QStringLiteral("Validated local draft · static preview");}
 int selected()const{return 0;}
 bool ready()const{return false;} // static preview intentionally disables forms
 bool busy()const{return running;}
 bool openedSource()const{return loaded;}
 bool valid()const{return loaded&&!running&&validated&&draft==verified;}
 QString status()const{return message;}
 Q_INVOKABLE void update(const QString &text);
 Q_INVOKABLE void saveAs(const QString &path);
 Q_INVOKABLE void saveUrl(const QUrl &url){if(url.isLocalFile()&&url.host().isEmpty()&&!url.hasQuery()&&!url.hasFragment())saveAs(url.toLocalFile());}
 Q_INVOKABLE void selectForm(int){}
signals:
 void changed();
 void opened();
private:
 void launch(const QString &op,const QString &destination={});
 void finish(int code,QProcess::ExitStatus exit);
 void stop(const QString &why);
 QProcess process;
 QTimer deadline,debounce;
 QString engine,path,initial,draft,verified,pending,revision,operation,failure,message;
 QByteArray response;
 QVariantMap model;
 bool loaded=false,running=false,validated=false,timedOut=false;
};
