#pragma once
#include <QObject>
#include <QProcess>
#include <QTimer>
#include <QVariantMap>
#include <QVariantList>
#include <QJsonObject>

class Controller final : public QObject {
 Q_OBJECT
 Q_PROPERTY(QVariantMap documentModel READ documentModel NOTIFY documentChanged)
 Q_PROPERTY(QString trust READ trust NOTIFY documentChanged)
 Q_PROPERTY(int selected READ selected NOTIFY changed)
 Q_PROPERTY(QVariantMap schema READ schema NOTIFY schemaChanged)
 Q_PROPERTY(QVariantMap values READ values NOTIFY changed)
 Q_PROPERTY(QVariantList outputs READ outputs NOTIFY changed)
 Q_PROPERTY(QString error READ error NOTIFY changed)
 Q_PROPERTY(bool busy READ busy NOTIFY changed)
 Q_PROPERTY(bool ready READ ready NOTIFY changed)
public:
 explicit Controller(QObject *parent=nullptr);
 ~Controller() override;
 QVariantMap documentModel() const{return m_document;}
 QString trust() const{return m_trust;}
 int selected() const{return m_selected;}
 QVariantMap schema() const{return m_schema;}
 QVariantMap values() const{return m_values;}
 QVariantList outputs() const{return m_outputs;}
 QString error() const{return m_error;}
 bool busy() const{return m_busy;}
 bool ready() const{return m_ready;}
 void start(const QString &engine,const QString &document,const QString &form);
 Q_INVOKABLE void setValue(const QString &name,const QString &value);
 void startViewer(const QString &engine,const QStringList &args);
 Q_INVOKABLE void selectForm(int index);
 Q_INVOKABLE void reset();
signals:
 void changed();
 void schemaChanged();
 void documentChanged();
private:
 void launch(const QString &engine,const QStringList &args);
 void send(const QJsonObject &request);
 void receive();
 void fail(const QString &message);
 QProcess process;
 QTimer timer;
 QByteArray buffer;
 QVariantMap m_schema,m_values,m_document;
 QString m_trust;
 int m_selected=0;
 bool m_viewer=false;
 QVariantList m_outputs;
 QString m_error;
 bool m_busy=false,m_ready=false,m_failed=false;
};
