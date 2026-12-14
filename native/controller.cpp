#include "controller.h"
#include <QFileInfo>
#include <QJsonDocument>
#include <QJsonArray>
#include <QProcessEnvironment>

namespace { constexpr qsizetype MaxResponse=4*1024*1024; }
Controller::Controller(QObject *parent):QObject(parent){
 timer.setSingleShot(true);
 timer.setInterval(5000);
 connect(&timer,&QTimer::timeout,this,[this]{fail(QStringLiteral("Document engine timed out."));});
 connect(&process,&QProcess::readyReadStandardOutput,this,&Controller::receive);
 connect(&process,&QProcess::readyReadStandardError,this,[this]{process.readAllStandardError();});
 connect(&process,&QProcess::errorOccurred,this,[this](QProcess::ProcessError){fail(QStringLiteral("Document engine unavailable."));});
 connect(&process,qOverload<int,QProcess::ExitStatus>(&QProcess::finished),this,[this](int,QProcess::ExitStatus){fail(QStringLiteral("Document engine stopped."));});
}
Controller::~Controller(){
 timer.stop();
 process.disconnect(this);
 if(process.state()!=QProcess::NotRunning){process.kill();process.waitForFinished(1000);}
}
void Controller::start(const QString &engine,const QString &document,const QString &form){
 launch(engine,{QStringLiteral("form-host"),document,form});
}
void Controller::startViewer(const QString &engine,const QStringList &args){
 m_viewer=true;launch(engine,args);
}
void Controller::launch(const QString &engine,const QStringList &args){
 if(m_busy||m_ready||m_failed)return;
 if(args.size()<2){fail(QStringLiteral("Invalid document request."));return;}
 QFileInfo executable(engine),source(args[1]);
 if(!executable.isAbsolute()||!executable.isFile()||!executable.isExecutable()||!source.isAbsolute()||!source.isFile()||source.isSymLink()){
  fail(QStringLiteral("Choose an absolute trusted engine and regular document path."));return;
 }
 if(m_viewer){
  const auto mode=args[0];
  const int expected=mode=="viewer-decrypt-auth-host"?5:mode=="viewer-auth-host"?4:mode=="viewer-decrypt-host"?3:(mode=="viewer-host"||mode=="viewer-package-host")?2:0;
  if(args.size()!=expected){fail(QStringLiteral("Invalid viewer mode or arguments."));return;}
  for(qsizetype i=2;i<args.size();++i){
   QFileInfo f(args[i]);
   if(!f.isAbsolute()||!f.isFile()||f.isSymLink()){fail(QStringLiteral("Choose absolute trusted regular key/signature paths."));return;}
  }
 }
 m_busy=true;emit changed();
 QProcessEnvironment environment;
 environment.insert(QStringLiteral("LANG"),QStringLiteral("C.UTF-8"));
 process.setProcessEnvironment(environment);
 process.setProgram(engine);
 process.setArguments(args);
 process.start();
 timer.start();
}
void Controller::fail(const QString &message){
 if(m_failed)return;
 m_failed=true;m_ready=false;m_busy=false;m_error=message;timer.stop();buffer.clear();
 m_schema.clear();m_values.clear();m_outputs.clear();m_document.clear();m_trust.clear();m_selected=0;emit schemaChanged();emit documentChanged();
 if(process.state()!=QProcess::NotRunning)process.kill();
 emit changed();
}
void Controller::send(const QJsonObject &request){
 if(!m_ready||m_busy||m_failed)return;
 QByteArray data=QJsonDocument(request).toJson(QJsonDocument::Compact)+'\n';
 if(data.size()>4096){m_error=QStringLiteral("Input too long.");emit changed();return;}
 m_busy=true;emit changed();
 if(process.write(data)!=data.size()){fail(QStringLiteral("Could not send update."));return;}
 timer.start();
}
void Controller::setValue(const QString &name,const QString &value){
 send({{"op","set"},{"name",name},{"value",value}});
}
void Controller::selectForm(int index){send({{"op","select"},{"index",index}});}
void Controller::reset(){send({{"op","reset"}});}
void Controller::receive(){
 if(m_failed){process.readAllStandardOutput();return;}
 buffer+=process.readAllStandardOutput();
 if(buffer.size()>(m_viewer?MaxResponse:128*1024)){fail(QStringLiteral("Engine response exceeds limit."));return;}
 const auto end=buffer.indexOf('\n');
 if(end<0)return;
 if(!m_busy||end!=buffer.size()-1){fail(QStringLiteral("Unexpected engine response."));return;}
 QJsonParseError err;
 auto doc=QJsonDocument::fromJson(buffer.left(end),&err);buffer.clear();
 auto o=doc.object();
 if(err.error!=QJsonParseError::NoError||!doc.isObject()||o.value("version").toInt()!=1||
    !o.value("ok").isBool()||!o.value("values").isObject()||!o.value("outputs").isArray()||
    (!m_ready&&(!o.value("schema").isObject()||!o.value("ok").toBool()))){
  fail(QStringLiteral("Invalid engine response."));return;
 }
 const bool initial=!m_ready;
 if(m_viewer && initial){
  if(!o.value("document").isObject()||!o.value("trust").isString()){fail(QStringLiteral("Invalid document response."));return;}
  m_document=o.value("document").toObject().toVariantMap();m_trust=o.value("trust").toString();
 }
 bool newSchema=o.value("schema").isObject()&&(initial||m_viewer);
 if(newSchema)m_schema=o.value("schema").toObject().toVariantMap();
 if(m_viewer)m_selected=o.value("selected").toInt();
 m_values=o.value("values").toObject().toVariantMap();
 m_outputs=o.value("outputs").toArray().toVariantList();
 m_error=o.value("ok").toBool()?QString():o.value("error").toString(QStringLiteral("Update rejected."));
 m_ready=true;m_busy=false;timer.stop();if(newSchema)emit schemaChanged();if(initial&&m_viewer)emit documentChanged();emit changed();
}
