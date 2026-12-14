#include "editorcontroller.h"
#include <QFileInfo>
#include <QJsonDocument>
#include <QJsonObject>
#include <QProcessEnvironment>
#include <QRegularExpression>
EditorController::EditorController(QObject *parent):QObject(parent){
 deadline.setSingleShot(true);deadline.setInterval(5000);
 debounce.setSingleShot(true);debounce.setInterval(250);
 connect(&debounce,&QTimer::timeout,this,[this]{if(loaded&&!running)launch("editor-preview");});
 connect(&deadline,&QTimer::timeout,this,[this]{stop("Engine timed out; inspect any requested copy before retry.");});
 connect(&process,&QProcess::readyReadStandardOutput,this,[this]{
  response+=process.readAllStandardOutput();
  if(response.size()>6*1024*1024)stop("Response limit exceeded.");
 });
 connect(&process,&QProcess::readyReadStandardError,this,[this]{process.readAllStandardError();});
 connect(&process,&QProcess::started,this,[this]{
  if(operation!="editor-open"&&!operation.startsWith("editor-recover")){
   auto bytes=pending.toUtf8();
   if(process.write(bytes)!=bytes.size()){stop("Could not send draft.");return;}
  }
  process.closeWriteChannel();
 });
 connect(&process,&QProcess::errorOccurred,this,[this](QProcess::ProcessError e){
  if(e==QProcess::FailedToStart){deadline.stop();running=false;validated=false;failure="Engine unavailable.";emit changed();}
 });
 connect(&process,qOverload<int,QProcess::ExitStatus>(&QProcess::finished),this,&EditorController::finish);
}
EditorController::~EditorController(){process.disconnect(this);if(process.state()!=QProcess::NotRunning){process.kill();process.waitForFinished(1000);}}
void EditorController::start(const QString &binary,const QString &document){
 QFileInfo e(binary),d(document);
 if(!e.isAbsolute()||!e.isFile()||!e.isExecutable()||!d.isAbsolute()||!d.isFile()||d.isSymLink()){failure="Choose trusted absolute engine and document paths.";emit changed();return;}
 engine=binary;path=document;launch("editor-open");
}
void EditorController::update(const QString &text){
 if(!loaded||text==draft)return;
 draft=text;recoveryMessage.clear();validated=false;failure.clear();message="Draft changed; validating…";model.clear();emit changed();debounce.start();
}
void EditorController::saveAs(const QString &destination){
 if(!valid())return;
 debounce.stop();launch("editor-save-as",destination);
}
void EditorController::checkpointUrl(const QUrl &url){if(url.isLocalFile()&&url.host().isEmpty()&&!url.hasQuery()&&!url.hasFragment())checkpoint(url.toLocalFile());}
void EditorController::restoreUrl(const QUrl &url){if(url.isLocalFile()&&url.host().isEmpty()&&!url.hasQuery()&&!url.hasFragment())restore(url.toLocalFile());}
void EditorController::checkpoint(const QString &destination){if(loaded&&!running){debounce.stop();launch("editor-checkpoint",destination);}}
void EditorController::restore(const QString &recovery){if(loaded&&!running){debounce.stop();launch("editor-recover",recovery);}}
namespace {
bool localUrl(const QUrl &u){return u.isLocalFile()&&u.host().isEmpty()&&!u.hasQuery()&&!u.hasFragment();}
bool trustedFile(const QString &p){QFileInfo f(p);return f.isAbsolute()&&f.isFile()&&!f.isSymLink()&&!p.contains(QChar::Null);}
}
void EditorController::checkpointEncryptedUrl(const QUrl &destination,const QString &recipients){
 if(!localUrl(destination)){failure="Choose a local encrypted recovery destination.";emit changed();return;}
 checkpointEncrypted(destination.toLocalFile(),recipients);
}
void EditorController::restoreEncryptedUrl(const QUrl &recovery,const QUrl &identity){
 if(!localUrl(recovery)||!localUrl(identity)){failure="Choose local recovery and private identity files.";emit changed();return;}
 restoreEncrypted(recovery.toLocalFile(),identity.toLocalFile());
}
void EditorController::checkpointEncrypted(const QString &destination,const QString &recipients){
 if(!loaded||running)return;
 if(recipients.size()>1040||!QFileInfo(destination).isAbsolute()||!destination.endsWith(".gmdrecover.age")){
  failure="Choose a new absolute encrypted recovery path and one to eight recipients.";emit changed();return;
 }
 const auto keys=recipients.split(QRegularExpression("[ \\t\\r\\n]+"),Qt::SkipEmptyParts);
 const QRegularExpression keyPattern("^age1[0-9a-z]{58}$");
 if(keys.isEmpty()||keys.size()>8){failure="Choose one to eight independently trusted age recipients.";emit changed();return;}
 for(const auto &key:keys)if(!keyPattern.match(key).hasMatch()||keys.count(key)!=1){
  failure="Invalid or duplicate age recipient.";emit changed();return;
 }
 debounce.stop();launch("editor-checkpoint-encrypted",destination,keys);
}
void EditorController::restoreEncrypted(const QString &recovery,const QString &identity){
 if(!loaded||running)return;
 if(!trustedFile(recovery)||!recovery.endsWith(".gmdrecover.age")||!trustedFile(identity)){
  failure="Choose a trusted encrypted recovery file and private regular identity file.";emit changed();return;
 }
 debounce.stop();launch("editor-recover-encrypted",recovery,{identity});
}
void EditorController::launch(const QString &op,const QString &destination,const QStringList &extra){
 if(running)return;
 if(op!="editor-open"&&!op.startsWith("editor-recover")&&(draft.toUtf8().size()>256*1024||QString::fromUtf8(draft.toUtf8())!=draft)){
  validated=false;failure="Draft exceeds byte limit or is not valid Unicode.";emit changed();return;
 }
 operation=op;pending=draft;response.clear();timedOut=false;running=true;failure.clear();message="Working…";emit changed();
 QStringList args;
 if(op.startsWith("editor-checkpoint"))args={op,revision,destination};
 else if(op.startsWith("editor-recover"))args={op,destination};
 else {args={op,path};if(op!="editor-open")args<<revision;if(op=="editor-save-as")args<<destination;}
 args.append(extra);
 QProcessEnvironment env;env.insert("LANG","C.UTF-8");process.setProcessEnvironment(env);
 process.setProgram(engine);process.setArguments(args);process.start();deadline.start();
}
void EditorController::stop(const QString &why){
 timedOut=true;validated=false;model.clear();failure=why;process.kill();emit changed();
}
void EditorController::finish(int code,QProcess::ExitStatus exit){
 deadline.stop();running=false;response+=process.readAllStandardOutput();
 if(timedOut){emit changed();return;}
 if(operation!="editor-open"&&pending!=draft){validated=false;message="Draft changed; validating…";debounce.start();emit changed();return;}
 QJsonParseError err;
 const auto doc=QJsonDocument::fromJson(response,&err);const auto obj=doc.object();
 if(code!=0||exit!=QProcess::NormalExit||response.size()>6*1024*1024||err.error!=QJsonParseError::NoError||!doc.isObject()||obj.value("version").toInt()!=1){
  if(operation=="editor-open"||operation=="editor-preview"||operation=="editor-save-as"){validated=false;model.clear();}
  failure=(operation=="editor-save-as"||operation.startsWith("editor-checkpoint"))?"Copy not confirmed. Original preserved; inspect destination before retry.":operation.startsWith("editor-recover")?"Recovery rejected. Current draft preserved.":"Draft rejected or original revision changed.";message.clear();emit changed();return;
 }
 if(operation.startsWith("editor-checkpoint")){
  if(!obj.value("saved").toBool()){failure="Recovery copy not confirmed; inspect destination.";emit changed();return;}
  recoveryMessage=operation=="editor-checkpoint-encrypted"?"Encrypted recovery copy verified for this draft. Not a saved document.":"Recovery copy verified for this draft. Not a saved document.";message=recoveryMessage;if(draft!=verified)debounce.start();emit changed();return;
 }
 if(operation.startsWith("editor-recover")){
  if(obj.value("revision").toString()!=revision||!obj.value("source").isString()){
   failure="Recovery belongs to a different source revision. Current draft preserved.";emit changed();return;
  }
  draft=obj.value("source").toString();recoveryMessage=operation=="editor-recover-encrypted"?"Encrypted recovery draft restored; no document overwritten.":"Recovery draft restored; no document overwritten.";validated=false;model.clear();message="Recovered draft; validating…";emit restored(draft);debounce.start();emit changed();return;
 }
 if(operation=="editor-save-as"){
  if(!obj.value("saved").toBool()){validated=false;failure="Save not confirmed; inspect destination.";emit changed();return;}
  saved=pending;recoveryMessage.clear();message="New copy saved and verified. Original preserved.";emit changed();return;
 }
 if(!obj.value("document").isObject()){failure="Invalid preview response.";validated=false;emit changed();return;}
 if(operation=="editor-open"){
  if(!obj.value("source").isString()||obj.value("revision").toString().size()!=64){failure="Invalid source response.";emit changed();return;}
  lineEnding=obj.value("newline").toString();if(lineEnding!="LF"&&lineEnding!="CRLF"){failure="Unsupported source newline convention.";emit changed();return;}
  initial=obj.value("source").toString();draft=initial;saved=initial;revision=obj.value("revision").toString();loaded=true;
 }
 model=obj.value("document").toObject().toVariantMap();verified=draft;validated=true;message="Valid draft · save a new copy";
 if(operation=="editor-open")emit opened();
 emit changed();
}
