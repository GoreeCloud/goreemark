#include "editorcontroller.h"
#include <QDateTime>
#include <QFileInfo>
#include <QJsonDocument>
#include <QJsonObject>
#include <QJsonArray>
#include <algorithm>
#include <QProcessEnvironment>
#include <QRegularExpression>
#include <QDir>
#include <QUuid>
#include <QCryptographicHash>
#include <QSettings>
#include <QStandardPaths>
namespace {
// Ordinary Save and the texts from before each save. These requests carry their own arguments and input.
bool directOperation(const QString &op){return op=="editor-save"||op=="editor-finish-save"||op=="editor-compare-file"||op.startsWith("editor-earlier-");}
bool transactionRead(const QString &op){return op=="editor-read-save-receipt"||op=="editor-inspect-interrupted-save"||op=="editor-recover-stage-copy";}
bool historyRead(const QString &op){return op.startsWith("editor-revision-inspect")||op.startsWith("editor-revision-diff")||op.startsWith("editor-revision-restore")||op=="editor-revision-verify-history";}
bool catalogOperation(const QString &op){return op.startsWith("editor-catalog-");}
bool identityCopy(const QString &op){return op=="editor-identity-copy";}
bool auxiliaryRead(const QString &op){return identityCopy(op)||historyRead(op)||transactionRead(op)||catalogOperation(op);}
}
EditorController::EditorController(QObject *parent):QObject(parent){
 store=QStandardPaths::writableLocation(QStandardPaths::GenericDataLocation)+"/goreemark/earlier";
 keeping=QSettings("GoreeCloud","GoreeMark Editor").value("keepEarlierTexts",true).toBool();
 autoTimer.setParent(this);
 autoTimer.setObjectName("automaticCheckpointTimer");
 autoTimer.setTimerType(Qt::PreciseTimer);
 connect(&autoTimer,&QTimer::timeout,this,&EditorController::automaticTick);
 deadline.setSingleShot(true);deadline.setInterval(5000);
 debounce.setSingleShot(true);debounce.setInterval(250);
 connect(&debounce,&QTimer::timeout,this,[this]{if(loaded&&!running)launch("editor-preview");});
 connect(&deadline,&QTimer::timeout,this,[this]{stop("The engine took too long. Look at any new file before you try again.");});
 connect(&process,&QProcess::readyReadStandardOutput,this,[this]{
  response+=process.readAllStandardOutput();
  if(response.size()>6*1024*1024)stop("The engine sent too much. Nothing was changed here.");
 });
 connect(&process,&QProcess::readyReadStandardError,this,[this]{process.readAllStandardError();});
 connect(&process,&QProcess::started,this,[this]{
  if(operation!="editor-open"&&!operation.startsWith("editor-recover")&&!auxiliaryRead(operation)){
   // Checking and copying start from the text that was opened, not from the file as it is now.
   const bool based=!fresh&&(operation=="editor-preview"||operation=="editor-save-as");
   const auto bytes=directOperation(operation)?directInput:based?baseAnd(pending):pending.toUtf8();
   if(process.write(bytes)!=bytes.size()){stop("The text could not be sent to the engine. Try again.");return;}
  }
  process.closeWriteChannel();
 });
 connect(&process,&QProcess::errorOccurred,this,[this](QProcess::ProcessError e){
  if(e==QProcess::FailedToStart){deadline.stop();running=false;pendingCopyPath.clear();process.setArguments({});if(directOperation(operation)){finishDirect(1,QProcess::CrashExit);return;}if(catalogOperation(operation)){catalogInfo.clear();catalogEntryStates.clear();catalogPath.clear();catalogExpectedNames.clear();catalogMatches=false;catalogMessage="The engine could not start. Look at any new list before you try again.";if(draft!=verified)debounce.start();}else if(transactionRead(operation)){txnIntent.clear();txnInspection.clear();txnPath.clear();txnMessage="The engine could not start. Try again.";if(draft!=verified)debounce.start();}else if(identityCopy(operation)){identityChange.clear();identityMessage="The engine could not start. No copy was confirmed, and the original is unchanged.";}else if(historyRead(operation)){historyInfo.clear();historyComparison.clear();historyPath.clear();historyMessage="The engine could not start. Try again.";}else validated=false;failure="The engine could not start. Install GoreeMark again if this stays.";if(autoOperation){autoOperation=false;stopAutomatic("Copies stopped, because the engine could not start.");}emit changed();}
 });
 connect(&process,qOverload<int,QProcess::ExitStatus>(&QProcess::finished),this,[this](int code,QProcess::ExitStatus exit){
  finish(code,exit);
  if(!running&&!nextOperation.isEmpty())idle();
 });
}
EditorController::~EditorController(){process.disconnect(this);if(process.state()!=QProcess::NotRunning){process.kill();process.waitForFinished(1000);}}
void EditorController::start(const QString &binary,const QString &document){
 QFileInfo e(binary),d(document);
 if(!e.isAbsolute()||!e.isFile()||!e.isExecutable()||!d.isAbsolute()||!d.isFile()||d.isSymLink()){failure="Choose trusted absolute engine and document paths.";emit changed();return;}
 engine=binary;path=document;launch("editor-open");
}
void EditorController::startNew(const QString &binary){
 QFileInfo e(binary);
 if(!e.isAbsolute()||!e.isFile()||!e.isExecutable()){failure="Choose a trusted absolute engine path.";emit changed();return;}
 engine=binary;fresh=true;launch("editor-open");
}
// A refused request says what to choose, a failed one says that nothing is confirmed. See the notices below.
bool EditorController::problem(const QString &notice){
 return notice.startsWith("Choose")||notice.contains("not confirmed")||notice.startsWith("The engine could not start")||notice.startsWith("Save your changes first");
}
QUrl EditorController::beside(const QString &ending)const{
 if(path.isEmpty())return {};
 const QFileInfo document(path);const int dot=ending.lastIndexOf('.');
 for(int i=1;i<100;++i){
  const auto file=document.absolutePath()+"/"+document.completeBaseName()+ending.left(dot)+(i>1?" "+QString::number(i):QString())+ending.mid(dot);
  const QFileInfo there(file);if(!there.exists()&&!there.isSymLink())return QUrl::fromLocalFile(file);
 }
 return {};
}
void EditorController::update(const QString &text){
 if(!loaded||text==draft)return;
 draft=text;recoveryMessage.clear();validated=false;failure.clear();message="Checking your text…";model.clear();saveWanted=false;emit changed();debounce.start();
}
void EditorController::saveAs(const QString &destination){
 if(!valid())return;
 if(!QFileInfo(destination).isAbsolute()||!destination.endsWith(".gmd")){failure="Choose a new file name that ends in .gmd.";emit changed();return;}
 // The engine never replaces a file either. Saying it here keeps the draft ready for another name.
 if(const QFileInfo there(destination);there.exists()||there.isSymLink()){failure="“"+there.fileName()+"” already exists. Choose another name. Nothing was changed.";emit changed();return;}
 pendingCopyPath=destination;
 if(automaticEnabled())stopAutomatic("Copies stopped, because another document was opened. The copies you have stay.");
 debounce.stop();launch("editor-save-as",destination);
}
void EditorController::checkpointUrl(const QUrl &url){if(url.isLocalFile()&&url.host().isEmpty()&&!url.hasQuery()&&!url.hasFragment())checkpoint(url.toLocalFile());}
void EditorController::restoreUrl(const QUrl &url){if(url.isLocalFile()&&url.host().isEmpty()&&!url.hasQuery()&&!url.hasFragment())restore(url.toLocalFile());}
void EditorController::checkpoint(const QString &destination){if(loaded&&!running){debounce.stop();launch("editor-checkpoint",destination);}}
void EditorController::restore(const QString &recovery){if(loaded&&!running){debounce.stop();launch("editor-recover",recovery);}}
namespace {
bool signerValid(const QJsonValue &v){return QRegularExpression("^SHA256:[A-Za-z0-9+/]{43}$").match(v.toString()).hasMatch();}
bool identityValid(const QJsonValue &v){return v.isNull()||QRegularExpression("^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$").match(v.toString()).hasMatch();}
bool digestValid(const QString &s){return QRegularExpression("^[0-9a-f]{64}$").match(s).hasMatch();}
bool localUrl(const QUrl &u){return u.isLocalFile()&&u.host().isEmpty()&&!u.hasQuery()&&!u.hasFragment();}
// One known state for each listed version, in the same order, and "verified" only when all are the same.
bool statesValid(const QJsonObject &obj,const QVariantList &entries){
 const auto states=obj.value("states").toArray();bool all=true;
 if(states.size()!=entries.size()||states.isEmpty())return false;
 for(qsizetype i=0;i<states.size();++i){
  const auto one=states.at(i).toObject();const auto state=one.value("state").toString();
  if(one.value("name").toString()!=entries.at(i).toMap().value("name").toString()||!QStringList{"same","changed","missing","unreadable"}.contains(state))return false;
  all=all&&state=="same";
 }
 return obj.value("records_verified").toBool()==all;
}
// Recheck count, order and types here, so a wrong reply is never shown as verified.
bool chainValid(const QJsonObject &obj,int expected){
 const auto is=[&obj](const char *key,bool value){const auto v=obj.value(QLatin1String(key));return v.isBool()&&v.toBool()==value;};
 const auto entries=obj.value("entries").toArray();
 if(!is("signatures_verified",true)||!is("links_verified",true)||!is("completeness_verified",false)||!is("time_verified",false)||expected<1||entries.size()!=expected||obj.value("count").toInt()!=expected)return false;
 for(int i=0;i<entries.size();++i){
  const auto e=entries.at(i).toObject();
  if(!digestValid(e.value("revision").toString())||!digestValid(e.value("parent").toString())||!signerValid(e.value("signer"))||!e.contains("document_id")||!identityValid(e.value("document_id")))return false;
  if(i>0){const auto before=entries.at(i-1).toObject();if(e.value("parent")!=before.value("revision")||e.value("document_id")!=before.value("document_id"))return false;}
 }
 return true;
}
QStringList validRecipients(const QString &input){
 if(input.size()>1040)return {};
 const auto keys=input.split(QRegularExpression("[ \\t\\r\\n]+"),Qt::SkipEmptyParts);
 const QRegularExpression pattern("^age1[0-9a-z]{58}$");
 if(keys.isEmpty()||keys.size()>8)return {};
 for(const auto &key:keys)if(!pattern.match(key).hasMatch()||keys.count(key)!=1)return {};
 return keys;
}
bool trustedDirectory(const QString &p){QFileInfo f(p);return f.isAbsolute()&&f.isDir()&&!f.isSymLink()&&!p.contains(QChar::Null);}
bool trustedFile(const QString &p){QFileInfo f(p);return f.isAbsolute()&&f.isFile()&&!f.isSymLink()&&!p.contains(QChar::Null);}
}
void EditorController::inspectRevision(const QUrl &record){
 if(!loaded||running)return;
 historyInfo.clear();historyComparison.clear();historyPath.clear();
 if(!localUrl(record)||!trustedFile(record.toLocalFile())||!record.toLocalFile().endsWith(".gmdrev")){
  historyMessage="Choose a version on this computer.";emit changed();return;
 }
 historyPath=record.toLocalFile();historyMessage="Opening the version…";
 debounce.stop();launch("editor-revision-inspect",historyPath);
}
void EditorController::inspectSignedRevision(const QUrl &record,const QUrl &signature,const QUrl &trustedKey){
 if(!loaded||running)return;
 clearHistory();
 if(!localUrl(record)||!localUrl(signature)||!localUrl(trustedKey)||!trustedFile(record.toLocalFile())||!record.toLocalFile().endsWith(".gmdrev")||!trustedFile(signature.toLocalFile())||!trustedFile(trustedKey.toLocalFile())){
  historyMessage="Choose a version, its signature and the public key of the person who signed it.";emit changed();return;
 }
 historyPath=record.toLocalFile();historyMessage="Checking the signature…";debounce.stop();
 launch("editor-revision-inspect-signed",historyPath,{signature.toLocalFile(),trustedKey.toLocalFile()});
}
void EditorController::verifySignedHistory(const QVariantList &records){
 if(!loaded||running)return;
 clearHistory();
 QStringList args;
 for(const auto &item:records){
  const auto entry=item.toMap();
  const QUrl record=entry.value("record").toUrl(),signature=entry.value("signature").toUrl(),key=entry.value("key").toUrl();
  if(!localUrl(record)||!localUrl(signature)||!localUrl(key)||!trustedFile(record.toLocalFile())||!record.toLocalFile().endsWith(".gmdrev")||!trustedFile(signature.toLocalFile())||!trustedFile(key.toLocalFile())){
   historyMessage="Choose a version, a signature and a public key for each one.";emit changed();return;
  }
  args<<record.toLocalFile()<<signature.toLocalFile()<<key.toLocalFile();
 }
 if(records.isEmpty()||records.size()>32){historyMessage="Choose 1 to 32 signed versions, the oldest first.";emit changed();return;}
 chainExpected=int(records.size());historyMessage="Checking the signatures…";debounce.stop();
 const auto first=args.takeFirst();launch("editor-revision-verify-history",first,args);
}
void EditorController::clearIdentity(){identityMessage.clear();emit changed();}
void EditorController::saveIdentityCopy(const QUrl &destination,const QString &change){
 if(!valid())return;
 if(dirty()){identityMessage="Save your changes first. The copy is made from the saved document.";emit changed();return;}
 const auto output=destination.toLocalFile();
 const bool allowed=docId.isEmpty()?change=="assign":change=="renew"||change=="remove";
 if(!allowed||!localUrl(destination)||!QFileInfo(output).isAbsolute()||!output.endsWith(".gmd")||output==path){
  identityMessage="Choose a new file name that ends in .gmd.";emit changed();return;
 }
 identityChange=change;identityMessage="Saving the copy…";debounce.stop();
 launch("editor-identity-copy",path,{revision,output,change});
}
void EditorController::compareRevision(const QUrl &record){
 if(!loaded||running||historyInfo.isEmpty()||historyInfo.value("encrypted").toBool())return;
 historyComparison.clear();
 if(!localUrl(record)||!trustedFile(record.toLocalFile())||!record.toLocalFile().endsWith(".gmdrev")){
  historyMessage="Choose another version on this computer.";emit changed();return;
 }
 comparePath=record.toLocalFile();historyMessage="Comparing…";debounce.stop();
 launch("editor-revision-diff",historyPath,{record.toLocalFile()});
}
void EditorController::restoreRevision(const QUrl &destination){
 if(!loaded||running||historyInfo.isEmpty()||historyInfo.value("encrypted").toBool())return;
 if(!localUrl(destination)||!QFileInfo(destination.toLocalFile()).isAbsolute()||!destination.toLocalFile().endsWith(".gmd")){
  historyMessage="Choose a new file name that ends in .gmd.";emit changed();return;
 }
 historyMessage="Bringing it back…";debounce.stop();
 launch("editor-revision-restore",historyPath,{historyInfo.value("revision").toString(),destination.toLocalFile()});
}
void EditorController::clearHistory(){
 if(running&&historyRead(operation))discardHistoryResult=true;
 historyInfo.clear();historyComparison.clear();historyChain.clear();historyPath.clear();historyMessage.clear();emit changed();
}
void EditorController::snapshotEncryptedRevision(const QUrl &destination,const QString &recipients){
 if(!valid())return;
 const auto keys=validRecipients(recipients);
 if(!localUrl(destination)||!QFileInfo(destination.toLocalFile()).isAbsolute()||!destination.toLocalFile().endsWith(".gmdrev.age")||keys.isEmpty()){
  failure="Choose a new file name that ends in .gmdrev.age, and one to eight different public keys.";emit changed();return;
 }
 debounce.stop();launch("editor-revision-snapshot-encrypted",destination.toLocalFile(),keys);
}
void EditorController::inspectEncryptedRevision(const QUrl &record,const QUrl &identity){
 if(!loaded||running)return;
 clearHistory();
 if(!localUrl(record)||!localUrl(identity)||!trustedFile(record.toLocalFile())||!record.toLocalFile().endsWith(".gmdrev.age")||!trustedFile(identity.toLocalFile())){
  historyMessage="Choose a locked version and the key file that opens it.";emit changed();return;
 }
 historyPath=record.toLocalFile();historyMessage="Opening the locked version…";debounce.stop();
 launch("editor-revision-inspect-encrypted",historyPath,{identity.toLocalFile()});
}
void EditorController::compareEncryptedRevision(const QUrl &record,const QUrl &leftIdentity,const QUrl &rightIdentity){
 if(!loaded||running||!historyInfo.value("encrypted").toBool())return;
 historyComparison.clear();
 if(!localUrl(record)||!localUrl(leftIdentity)||!localUrl(rightIdentity)||!trustedFile(record.toLocalFile())||!record.toLocalFile().endsWith(".gmdrev.age")||!trustedFile(leftIdentity.toLocalFile())||!trustedFile(rightIdentity.toLocalFile())){
  historyMessage="Choose a locked version and both key files.";emit changed();return;
 }
 comparePath=record.toLocalFile();historyMessage="Comparing…";debounce.stop();
 launch("editor-revision-diff-encrypted",historyPath,{leftIdentity.toLocalFile(),record.toLocalFile(),rightIdentity.toLocalFile()});
}
void EditorController::exportEncryptedRevisionPlaintext(const QUrl &destination,const QUrl &identity){
 if(!loaded||running||!historyInfo.value("encrypted").toBool())return;
 if(!localUrl(destination)||!localUrl(identity)||!trustedFile(identity.toLocalFile())||!QFileInfo(destination.toLocalFile()).isAbsolute()||!destination.toLocalFile().endsWith(".gmd")){
  historyMessage="Choose a new file name that ends in .gmd, and the key file.";emit changed();return;
 }
 historyMessage="Saving the unlocked file…";debounce.stop();
 launch("editor-revision-restore-plaintext",historyPath,{identity.toLocalFile(),historyInfo.value("revision").toString(),destination.toLocalFile()});
}
void EditorController::clearCatalog(){
 if(running&&catalogOperation(operation))discardCatalogResult=true;
 catalogInfo.clear();catalogEntryStates.clear();catalogPath.clear();catalogExpectedNames.clear();catalogMatches=false;catalogMessage.clear();emit changed();
}
bool EditorController::catalogRecords(const QString &output,const QVariantList &records,const QString &suffix,QStringList &paths,QStringList &names)const{
 const auto parent=QFileInfo(output).absolutePath();
 for(const auto &record:records){
  const QUrl url=record.toUrl();const auto file=url.toLocalFile();const QFileInfo info(file);
  if(!localUrl(url)||!trustedFile(file)||!file.endsWith(suffix)||info.absolutePath()!=parent||names.contains(info.fileName()))return false;
  paths<<file;names<<info.fileName();
 }
 return !paths.isEmpty()&&paths.size()<=32;
}
void EditorController::createCatalog(const QUrl &destination,const QVariantList &records){
 if(!loaded||running)return;
 clearCatalog();
 const auto output=destination.toLocalFile();
 if(!localUrl(destination)||!QFileInfo(output).isAbsolute()||!output.endsWith(".gmdcat")||records.isEmpty()||records.size()>32){
  catalogMessage="Choose 1 to 32 versions and a new name for the list.";emit changed();return;
 }
 QStringList paths,names;
 if(!catalogRecords(output,records,".gmdrev",paths,names)){
  catalogMessage="Choose different versions from the folder that the list goes in.";emit changed();return;
 }
 catalogExpectedNames=names;catalogPath=output;catalogMessage="Making the list…";debounce.stop();
 launch("editor-catalog-create",output,paths);
}
void EditorController::inspectCatalog(const QUrl &record){
 if(!loaded||running)return;
 clearCatalog();
 if(!localUrl(record)||!trustedFile(record.toLocalFile())||!record.toLocalFile().endsWith(".gmdcat")){
  catalogMessage="Choose a list on this computer.";emit changed();return;
 }
 catalogPath=record.toLocalFile();catalogMessage="Opening the list…";debounce.stop();
 launch("editor-catalog-inspect",catalogPath);
}
void EditorController::verifyCatalog(){
 if(!loaded||running||catalogInfo.isEmpty()||catalogInfo.value("encrypted").toBool())return;
 catalogMatches=false;catalogEntryStates.clear();catalogMessage="Checking the versions…";debounce.stop();
 launch("editor-catalog-states",catalogPath,{catalogInfo.value("catalog_sha256").toString()});
}
void EditorController::createEncryptedCatalog(const QUrl &destination,const QVariantList &records,const QUrl &recordIdentity,const QString &recipient){
 if(!loaded||running)return;
 clearCatalog();
 const auto output=destination.toLocalFile();
 const auto keys=validRecipients(recipient);
 if(!localUrl(destination)||!QFileInfo(output).isAbsolute()||!output.endsWith(".gmdcat.age")||records.isEmpty()||records.size()>32
  ||!localUrl(recordIdentity)||!trustedFile(recordIdentity.toLocalFile())||keys.size()!=1){
  catalogMessage="Choose 1 to 32 locked versions, the key file that opens them, one public key for the list and a new name for it.";emit changed();return;
 }
 QStringList paths,names;
 if(!catalogRecords(output,records,".gmdrev.age",paths,names)){
  catalogMessage="Choose different locked versions from the folder that the list goes in.";emit changed();return;
 }
 catalogMessage="Making the locked list…";debounce.stop();
 launch("editor-catalog-create-encrypted",output,QStringList{recordIdentity.toLocalFile(),keys.constFirst()}+paths);
}
void EditorController::inspectEncryptedCatalog(const QUrl &record,const QUrl &catalogIdentity){
 if(!loaded||running)return;
 clearCatalog();
 if(!localUrl(record)||!localUrl(catalogIdentity)||!trustedFile(record.toLocalFile())||!record.toLocalFile().endsWith(".gmdcat.age")||!trustedFile(catalogIdentity.toLocalFile())){
  catalogMessage="Choose a locked list and the key file that opens it.";emit changed();return;
 }
 catalogPath=record.toLocalFile();catalogMessage="Opening the locked list…";debounce.stop();
 launch("editor-catalog-inspect-encrypted",catalogPath,{catalogIdentity.toLocalFile()});
}
void EditorController::verifyEncryptedCatalog(const QUrl &catalogIdentity,const QUrl &recordIdentity){
 if(!loaded||running||!catalogInfo.value("encrypted").toBool())return;
 catalogMatches=false;catalogEntryStates.clear();
 if(!localUrl(catalogIdentity)||!localUrl(recordIdentity)||!trustedFile(catalogIdentity.toLocalFile())||!trustedFile(recordIdentity.toLocalFile())){
  catalogMessage="Choose the key file for the list and the one for its versions.";emit changed();return;
 }
 catalogMessage="Checking the versions…";debounce.stop();
 launch("editor-catalog-states-encrypted",catalogPath,{catalogInfo.value("catalog_sha256").toString(),catalogIdentity.toLocalFile(),recordIdentity.toLocalFile()});
}
void EditorController::clearTransaction(){
 if(running&&transactionRead(operation))discardTxnResult=true;
 txnIntent.clear();txnInspection.clear();txnPath.clear();txnMessage.clear();emit changed();
}
void EditorController::readReceipt(const QUrl &receipt){
 if(!loaded||running)return;
 clearTransaction();
 if(!localUrl(receipt)||!trustedFile(receipt.toLocalFile())||!receipt.toLocalFile().endsWith(".gmdtxn")){
  txnMessage="Choose a safety note on this computer.";emit changed();return;
 }
 txnPath=receipt.toLocalFile();txnMessage="Opening the safety note…";debounce.stop();
 launch("editor-read-save-receipt",txnPath);
}
void EditorController::inspectReceiptFiles(){
 if(!loaded||running||txnIntent.isEmpty())return;
 txnInspection.clear();txnMessage="Looking at the files…";debounce.stop();
 const QDir parent=QFileInfo(txnPath).absoluteDir();
 launch("editor-inspect-interrupted-save",parent.filePath(txnIntent.value("source").toString()),
  {txnIntent.value("before").toString(),txnIntent.value("after").toString(),parent.filePath(txnIntent.value("backup").toString()),parent.filePath(txnIntent.value("stage").toString())});
}
void EditorController::recoverReceiptCopy(const QUrl &destination,bool useBackup){
 if(!loaded||running||txnIntent.isEmpty()||txnInspection.isEmpty())return;
 const auto state=[this](const QString &key){return txnInspection.value(key).toMap().value("state").toString();};
 if(state("stage")!="candidate"||state(useBackup?"backup":"source")!="original")return;
 if(!localUrl(destination)||!QFileInfo(destination.toLocalFile()).isAbsolute()||!destination.toLocalFile().endsWith(".gmd")){
  txnMessage="Choose a new file name that ends in .gmd.";emit changed();return;
 }
 txnMessage="Getting the new text back…";debounce.stop();
 const QDir parent=QFileInfo(txnPath).absoluteDir();
 launch("editor-recover-stage-copy",txnPath,{txnIntent.value("record_sha256").toString(),
  parent.filePath(txnIntent.value(useBackup?"backup":"source").toString()),
  parent.filePath(txnIntent.value("stage").toString()),destination.toLocalFile()});
}
QByteArray EditorController::encoded(const QString &text)const{
 auto bytes=text.toUtf8();if(lineEnding=="CRLF")bytes.replace("\n","\r\n");return bytes;
}
void EditorController::direct(const QString &op,const QStringList &args,const QByteArray &input){
 if(!loaded||locked()||fresh)return;
 // A check and the list beside the text never make the person wait or press again.
 if(running){if(op!="editor-earlier-list"){nextOperation=op;nextArguments=args;nextInput=input;}return;}
 debounce.stop();directArguments=args;directInput=input;launch(op);
}
void EditorController::setKeepEarlier(bool keep){
 if(keep==keeping)return;
 keeping=keep;QSettings("GoreeCloud","GoreeMark Editor").setValue("keepEarlierTexts",keep);emit changed();
}
void EditorController::save(){
 if(fresh||!fileSaveable||!dirty()||locked())return;
 // The check of the newest letters may still be running. The text is saved right after it.
 if(!valid()){if(failure.isEmpty()){saveWanted=true;emit changed();if(!running){debounce.stop();launch("editor-preview");}}return;}
 saveOver(revision);
}
void EditorController::saveOverOther(){if(valid()&&!fresh&&digestValid(fileNow.value("revision").toString()))saveOver(fileNow.value("revision").toString());}
void EditorController::saveOver(const QString &over){
 saveWanted=false;saveTarget=over;fileNow.clear();
 direct("editor-save",QStringList{path}+baseArguments()+QStringList{over,keeping?"keep":"forget",store},baseAnd(draft));
}
void EditorController::compareWithFile(){direct("editor-compare-file",{path},draft.toUtf8());}
void EditorController::clearChangedFile(){if(locked()||fileNow.isEmpty())return;fileNow.clear();message="Not saved. The file has the text of another program.";emit changed();}
void EditorController::finishUnfinished(bool newer){
 if(!stoppedSave.isEmpty())direct("editor-finish-save",{path,store,newer?"newer":"file",revision,stoppedSave.value("revision").toString()});
}
void EditorController::watchEarlier(bool on){
 watching=on;if(!on){earlierTexts.clear();earlierOne.clear();earlierMessage.clear();emit changed();}else idle();
}
void EditorController::openEarlier(const QString &id){earlierOne.clear();earlierMessage.clear();direct("editor-earlier-open",{path,store,id},draft.toUtf8());}
void EditorController::closeEarlier(){if(locked())return;earlierOne.clear();earlierMessage.clear();emit changed();}
void EditorController::bringBackEarlier(){
 if(locked()||!earlierOne.value("source").isValid())return;
 const auto text=earlierOne.value("source").toString();earlierOne.clear();emit broughtBack(text);
 recoveryMessage="The earlier text is in this window. The file changes when you save.";emit changed();
}
void EditorController::copyEarlier(const QUrl &destination){
 if(locked()||earlierOne.isEmpty())return;
 const auto file=destination.toLocalFile();
 if(!localUrl(destination)||!QFileInfo(file).isAbsolute()||!file.endsWith(".gmd")||QFileInfo(file).exists()){earlierMessage="Choose a new file name that ends in .gmd.";emit changed();return;}
 earlierMessage.clear();direct("editor-earlier-copy",{path,store,earlierOne.value("id").toString(),file});
}
void EditorController::deleteEarlier(){earlierMessage.clear();direct("editor-earlier-clear",{path,store});}
void EditorController::refuseSave(const QString &reason){saveReason=reason;message=reason=="unclear"?"It isn’t clear yet whether this was saved. Try again; that is safe.":"Not saved. The file is unchanged.";}
// Work that waited for the engine: first the check, then the save, then the list beside the text.
void EditorController::idle(){
 if(!loaded||running)return;
 if(!nextOperation.isEmpty()){
  const auto op=nextOperation;nextOperation.clear();direct(op,nextArguments,nextInput);nextArguments.clear();nextInput.clear();return;
 }
 if(draft!=verified||!validated){if(failure.isEmpty())debounce.start();return;}
 if(saveWanted){save();return;}
 if(watching&&!fresh)direct("editor-earlier-list",{path,store},draft.toUtf8());
}
namespace {
bool differenceValid(const QJsonValue &v){
 const auto d=v.toObject();const auto detail=d.value("detail").toString();
 return d.value("identical").isBool()&&d.value("rows").isArray()&&d.value("left_changed_lines").isDouble()&&d.value("right_changed_lines").isDouble()&&(detail=="complete"||detail=="summary-only");
}
}
void EditorController::finishDirect(int code,QProcess::ExitStatus exit){
 const auto op=operation;process.setArguments({});directInput.clear();directArguments.clear();
 QJsonParseError err;const auto doc=QJsonDocument::fromJson(response,&err);const auto obj=doc.object();
 const bool good=!timedOut&&code==0&&exit==QProcess::NormalExit&&response.size()<=6*1024*1024&&err.error==QJsonParseError::NoError&&doc.isObject()&&obj.value("version").toInt()==1;
 response.clear();failure.clear();
 const auto state=obj.value("state").toString();const auto other=obj.value("revision").toString();
 // Another program changed the file: remember exactly what the person is asked about.
 const auto elsewhere=[&]{fileNow={{"revision",other},{"modified",obj.value("modified").toDouble()}};message="Not saved. Waiting for your answer.";};
 // Refreshing the list beside the text is not news.
 if(op!="editor-earlier-list")message=draft==verified&&validated?"Your text is unchanged.":"Checking your text…";
 bool now=false,reopen=false;
 if(op=="editor-save"){
  const auto next=QString::fromLatin1(QCryptographicHash::hash(encoded(pending),QCryptographicHash::Sha256).toHex());
  const bool done=good&&obj.value("saved").toBool()&&obj.value("previous_revision").toString()==saveTarget&&other==next&&obj.value("kept").isBool()&&pending==draft;
  if(done){
   revision=next;initial=pending;saved=pending;verified=pending;validated=true;saveReason.clear();recoveryMessage.clear();
   fileTime=obj.value("modified").toDouble();savedTime=fileTime;now=true;
   message=obj.value("kept").toBool()?"Saved. The text from before is kept in More, under Saved versions.":"Saved.";
  }else if(good&&!obj.value("saved").toBool()&&state=="changed"&&digestValid(other)){saveReason.clear();elsewhere();}
  else refuseSave(good&&!obj.value("saved").toBool()&&state=="failed"&&!obj.value("reason").toString().isEmpty()?obj.value("reason").toString():"unclear");
 }else if(op=="editor-finish-save"){
  if(good&&obj.value("saved").toBool()&&(state=="newer"||state=="kept")){stoppedSave.clear();reopen=state=="newer";message="Your text is unchanged. The newer one is under Saved versions.";}
  else{stoppedSave.clear();message="Not done. Both texts are still there. Open the document again to choose.";}
 }else if(op=="editor-compare-file"){
  if(good&&digestValid(other)&&differenceValid(obj.value("difference")))fileNow={{"revision",other},{"modified",obj.value("modified").toDouble()},{"difference",obj.value("difference").toObject().toVariantMap()}};
  else fileNow.insert("failed",true);
  message="Not saved. Waiting for your answer.";
 }else if(op=="editor-earlier-list"){
  earlierTexts=good&&watching?obj.value("entries").toArray().toVariantList():QVariantList();shelf=good?obj.value("folder").toString():QString();
  if(!good&&watching)earlierMessage="The earlier texts can’t be read. Your document is unchanged.";
 }else if(op=="editor-earlier-open"){
  if(good&&differenceValid(obj.value("difference"))&&obj.value("source").isString())earlierOne=obj.toVariantMap();
  else earlierMessage="This earlier text can’t be opened. Your document is unchanged.";
 }else if(op=="editor-earlier-copy"){
  earlierMessage=good&&obj.value("saved").toBool()?"Saved as a new file. Your document is unchanged.":"Result not confirmed. Your document is unchanged. Look at any new file before you try again.";
 }else if(op=="editor-earlier-clear"){
  earlierMessage=good&&obj.value("cleared").toBool()?"Deleted. Your document is unchanged.":"Result not confirmed. Your document is unchanged.";
 }
 if(reopen){loaded=false;launch("editor-open");return;}
 emit changed();
 if(now)emit savedNow();
 if(op!="editor-earlier-list"||draft!=verified||saveWanted)idle();
}
void EditorController::snapshotUrl(const QUrl &destination){
 if(!valid())return;
 if(!localUrl(destination)||!QFileInfo(destination.toLocalFile()).isAbsolute()||!destination.toLocalFile().endsWith(".gmdrev")){
  failure="Choose a new file name that ends in .gmdrev.";emit changed();return;
 }
 debounce.stop();launch("editor-revision-snapshot",destination.toLocalFile());
}
void EditorController::checkpointEncryptedUrl(const QUrl &destination,const QString &recipients){
 if(!localUrl(destination)){failure="Choose a new file name on this computer that ends in .gmdrecover.age.";emit changed();return;}
 checkpointEncrypted(destination.toLocalFile(),recipients);
}
void EditorController::restoreEncryptedUrl(const QUrl &recovery,const QUrl &identity){
 if(!localUrl(recovery)||!localUrl(identity)){failure="Choose a recovery copy and its key file on this computer.";emit changed();return;}
 restoreEncrypted(recovery.toLocalFile(),identity.toLocalFile());
}
void EditorController::checkpointEncrypted(const QString &destination,const QString &recipients){
 if(!loaded||running)return;
 if(recipients.size()>1040||!QFileInfo(destination).isAbsolute()||!destination.endsWith(".gmdrecover.age")){
  failure="Choose a new file name that ends in .gmdrecover.age, and one to eight public keys.";emit changed();return;
 }
 const auto keys=validRecipients(recipients);
 if(keys.isEmpty()){failure="A public key is not valid, or it is there twice.";emit changed();return;}
 debounce.stop();launch("editor-checkpoint-encrypted",destination,keys);
}
void EditorController::restoreEncrypted(const QString &recovery,const QString &identity){
 if(!loaded||running)return;
 if(!trustedFile(recovery)||!recovery.endsWith(".gmdrecover.age")||!trustedFile(identity)){
  failure="Choose a locked recovery copy and the key file that opens it.";emit changed();return;
 }
 debounce.stop();launch("editor-recover-encrypted",recovery,{identity});
}
void EditorController::enableAutomatic(const QUrl &directory,const QString &recipients,int seconds){
 if(!loaded||running||automaticEnabled())return;
 const auto keys=validRecipients(recipients);
 if(!localUrl(directory)||!trustedDirectory(directory.toLocalFile())||keys.isEmpty()||seconds<10||seconds>300){
  autoMessage="Not switched on. Choose a folder on this computer that only you can change, and a valid public key.";emit changed();return;
 }
 autoDirectory=directory.toLocalFile();autoRecipients=keys;autoLastDigest.clear();autoCount=0;
 autoMessage="Copies are on. At most 16 are made, and none is deleted for you.";
 autoTimer.start(seconds*1000);emit changed();
}
void EditorController::stopAutomatic(const QString &notice){
 autoTimer.stop();autoDirectory.clear();autoRecipients.clear();autoLastDigest.clear();autoMessage=notice;emit changed();
}
void EditorController::disableAutomatic(){
 if(automaticEnabled())stopAutomatic("Copies are off. The copies you have stay.");
}
void EditorController::automaticTick(){
 if(!automaticEnabled()||!loaded||running||!dirty())return;
 const auto bytes=draft.toUtf8();
 if(bytes.size()>256*1024||QString::fromUtf8(bytes)!=draft){stopAutomatic("Copies stopped, because the text is too long.");return;}
 const auto digest=QCryptographicHash::hash(bytes,QCryptographicHash::Sha256);
 if(digest==autoLastDigest)return;
 if(!trustedDirectory(autoDirectory)){stopAutomatic("Copies stopped, because the folder can’t be used any more.");return;}
 if(autoCount>=16){stopAutomatic("Copies stopped after 16 of them. The copies you have stay.");return;}
 const auto destination=QDir(autoDirectory).filePath("checkpoint-"+QUuid::createUuid().toString(QUuid::WithoutBraces)+".gmdrecover.age");
 debounce.stop();
 autoOperation=true;
 launch("editor-checkpoint-encrypted",destination,autoRecipients);
 if(!running&&autoOperation){autoOperation=false;stopAutomatic("Copies stopped, because the text could not be copied.");}
}
void EditorController::launch(const QString &op,const QString &destination,const QStringList &extra){
 if(running)return;
 // These need the original file, and a new document has none before its first save.
 if(fresh&&(directOperation(op)||identityCopy(op)||op.startsWith("editor-revision-snapshot"))){failure="Save the document first.";emit changed();return;}
 if(op!="editor-open"&&!op.startsWith("editor-recover")&&!auxiliaryRead(op)&&op!="editor-finish-save"&&op!="editor-earlier-copy"&&op!="editor-earlier-clear"&&(draft.toUtf8().size()>256*1024||QString::fromUtf8(draft.toUtf8())!=draft)){
  validated=false;failure="The text is too long, or has characters that can’t be saved.";emit changed();return;
 }
 discardHistoryResult=false;discardTxnResult=false;discardCatalogResult=false;if(historyRead(op))historyChain.clear();operation=op;pending=draft;response.clear();timedOut=false;running=true;failure.clear();message=op=="editor-save"?"Saving…":op=="editor-preview"||op=="editor-earlier-list"?message:"Working…";emit changed();
 QStringList args;
 if(directOperation(op))args=QStringList{op}+directArguments;
 else if(op.startsWith("editor-checkpoint"))args={op,revision,destination};
 else if(op.startsWith("editor-recover")||auxiliaryRead(op))args={op,destination};
 else if(fresh)args=op=="editor-open"?QStringList{"editor-new"}:op=="editor-save-as"?QStringList{"editor-new-save",destination}:QStringList{"editor-new-preview"};
 else if(op=="editor-open")args={"editor-begin",path,store};
 else if(op=="editor-preview")args=QStringList{"editor-check"}+baseArguments();
 else if(op=="editor-save-as")args=QStringList{"editor-save-copy"}+baseArguments()+QStringList{destination};
 else {args={op,path,revision};if(op.startsWith("editor-revision-snapshot"))args<<destination;}
 args.append(extra);
 QProcessEnvironment env;env.insert("LANG","C.UTF-8");process.setProcessEnvironment(env);
 process.setProgram(engine);process.setArguments(args);process.start();deadline.start();
}
void EditorController::stop(const QString &why){
 timedOut=true;if(!auxiliaryRead(operation)&&!directOperation(operation)){validated=false;model.clear();}failure=why;process.kill();emit changed();
}
void EditorController::finish(int code,QProcess::ExitStatus exit){
 deadline.stop();running=false;response+=process.readAllStandardOutput();
 QString copyDestination;copyDestination.swap(pendingCopyPath);
 const bool automatic=autoOperation;autoOperation=false;
 if(directOperation(operation)){finishDirect(code,exit);return;}
 if(identityCopy(operation)){
  process.setArguments({});
  const auto change=identityChange;identityChange.clear();
  QJsonParseError err;const auto doc=QJsonDocument::fromJson(response,&err);const auto obj=doc.object();const auto id=obj.value("document_id");
  const bool good=!timedOut&&code==0&&exit==QProcess::NormalExit&&response.size()<=65536&&err.error==QJsonParseError::NoError&&doc.isObject()&&obj.value("version").toInt()==1&&obj.value("saved").toBool()
   &&obj.value("previous_revision").toString()==revision&&digestValid(obj.value("revision").toString())&&obj.value("revision").toString()!=revision
   &&identityValid(id)&&(change=="remove"?id.isNull():id.isString()&&id.toString()!=docId);
  identityMessage=!good?"Result not confirmed. The original is unchanged. Look at any new file before you try again."
   :change=="remove"?QString("New copy saved without a document ID. You are still editing the original.")
   :"New copy saved with ID "+id.toString()+". You are still editing the original.";
  response.clear();message="Your document is unchanged.";if(draft!=verified)debounce.start();emit changed();return;
 }
 if(catalogOperation(operation)){
  process.setArguments({});
  const bool sealed=operation.endsWith("-encrypted");
  const QString kind=sealed?"goreemark-encrypted-revision-catalog":"goreemark-revision-catalog",suffix=sealed?".gmdrev.age":".gmdrev";
  QJsonParseError err;const auto doc=QJsonDocument::fromJson(response,&err);const auto obj=doc.object();
  const bool good=!timedOut&&code==0&&exit==QProcess::NormalExit&&response.size()<=65536&&err.error==QJsonParseError::NoError&&doc.isObject()&&obj.value("version").toInt()==1&&obj.value("encrypted").toBool()==sealed&&obj.value("ancestry_verified").isBool()&&!obj.value("ancestry_verified").toBool();
  const auto manifest=obj.value("catalog").toObject();const auto entries=manifest.value("entries").toArray();
  bool manifestGood=manifest.value("version").toInt()==1&&manifest.value("kind").toString()==kind&&digestValid(manifest.value("catalog_sha256").toString())&&!entries.isEmpty()&&entries.size()<=32;
  QStringList names;
  for(const auto &value:entries){
   const auto entry=value.toObject();const auto name=entry.value("name").toString();
   const auto size=entry.value("bytes").toInt(-1),lines=entry.value("lines").toInt(-1);
   if(!value.isObject()||name.isEmpty()||!name.endsWith(suffix)||name.toUtf8().size()>255||name.contains('/')||name.contains('\\')||name.contains(QRegularExpression("[\\x00-\\x1f\\x7f-\\x9f]"))||names.contains(name)
    ||!digestValid(entry.value("file_sha256").toString())||!digestValid(entry.value("parent").toString())||!digestValid(entry.value("revision").toString())||size<1||size>256*1024||lines<1||lines>256*1024
    ||(entry.value("newline").toString()!="LF"&&entry.value("newline").toString()!="CRLF"))manifestGood=false;
   names<<name;
  }
  auto expectedNames=catalogExpectedNames;
  std::sort(names.begin(),names.end());std::sort(expectedNames.begin(),expectedNames.end());
  if(discardCatalogResult){catalogInfo.clear();catalogPath.clear();catalogMatches=false;catalogMessage.clear();}
  else if(good&&operation=="editor-catalog-create-encrypted"&&obj.value("saved").toBool()&&!obj.contains("catalog")){
   catalogMessage="Locked list saved. Open it once with its key, to be sure that you can.";
  }else if(good&&manifestGood&&((operation=="editor-catalog-create"&&obj.value("saved").toBool()&&names==expectedNames)||((operation=="editor-catalog-inspect"||operation=="editor-catalog-inspect-encrypted")&&obj.value("records_verified").isBool()&&!obj.value("records_verified").toBool()))){
   catalogInfo=manifest.toVariantMap();catalogInfo.insert("encrypted",sealed);catalogMatches=false;catalogMessage=sealed?"List opened. Its versions are not checked yet.":operation=="editor-catalog-create"?"List made. Its versions are not checked yet.":"List opened. Its versions are not checked yet.";
  }else if(good&&(operation=="editor-catalog-states"||operation=="editor-catalog-states-encrypted")&&catalogInfo.value("encrypted").toBool()==sealed&&obj.value("records_verified").isBool()&&obj.value("catalog_sha256").toString()==catalogInfo.value("catalog_sha256").toString()
   &&statesValid(obj,catalogInfo.value("entries").toList())){
   catalogEntryStates=obj.value("states").toArray().toVariantList();catalogMatches=obj.value("records_verified").toBool();
   catalogMessage=catalogMatches?"All versions are the same as when the list was made. Who made them is not checked.":"Some versions are not the same as when the list was made.";
  }else{
   catalogInfo.clear();catalogEntryStates.clear();catalogPath.clear();catalogMatches=false;catalogMessage="Result not confirmed. Nothing you had was changed. Open the list again. Lists and versions must be in a folder that only you can open.";
  }
  catalogExpectedNames.clear();response.clear();message=draft==verified?"Your text is unchanged.":"Checking your text…";
  if(draft!=verified){debounce.start();}emit changed();return;
 }
 if(transactionRead(operation)){
  process.setArguments({});
  QJsonParseError err;const auto doc=QJsonDocument::fromJson(response,&err);const auto obj=doc.object();
  const bool good=!timedOut&&code==0&&exit==QProcess::NormalExit&&response.size()<=65536&&err.error==QJsonParseError::NoError&&doc.isObject()&&obj.value("version").toInt()==1;
  const auto noProof=[&obj](const QString &key){return obj.value(key).isBool()&&!obj.value(key).toBool();};
  const auto intent=obj.value("intent").toObject();
  const auto name=[&intent](const QString &key){const auto s=intent.value(key).toString();return !s.isEmpty()&&s.size()<=255&&!s.contains('/')&&!s.contains('\\')&&!s.contains(QChar::Null)&&s!="."&&s!="..";};
  const auto stateValid=[](const QJsonValue &v){const auto o=v.toObject();const auto state=o.value("state").toString();return state=="missing"||((state=="original"||state=="candidate"||state=="other")&&digestValid(o.value("revision").toString())&&o.value("bytes").isDouble());};
  if(discardTxnResult){txnIntent.clear();txnInspection.clear();txnPath.clear();txnMessage.clear();}
  else if(good&&operation=="editor-read-save-receipt"&&noProof("completion_verified")&&noProof("provenance_verified")&&noProof("durability_verified")
   &&intent.value("kind").toString()=="goreemark-save-intent"&&intent.value("version").toInt()==1&&name("source")&&name("backup")&&name("stage")
   &&intent.value("source").toString().endsWith(".gmd")&&intent.value("backup").toString().endsWith(".gmd")
   &&QRegularExpression("^\\.goreemark-stage-[0-9]+-[0-9]+$").match(intent.value("stage").toString()).hasMatch()
   &&digestValid(intent.value("before").toString())&&digestValid(intent.value("after").toString())&&digestValid(intent.value("record_sha256").toString())){
    txnIntent=intent.toVariantMap();txnMessage="Safety note opened. Check that it is yours, then look at its files.";
  }else if(good&&operation=="editor-inspect-interrupted-save"&&noProof("provenance_verified")&&noProof("durability_verified")&&stateValid(obj.value("source"))&&stateValid(obj.value("backup"))&&stateValid(obj.value("stage"))){
    txnInspection=obj.toVariantMap();txnMessage="Files checked. Nothing was changed.";
  }else if(good&&operation=="editor-recover-stage-copy"&&obj.value("recovered").toBool()&&noProof("provenance_verified")&&noProof("transaction_completion_verified")
   &&obj.value("revision").toString()==txnIntent.value("after").toString()&&obj.value("receipt_record_sha256").toString()==txnIntent.value("record_sha256").toString()){
    txnInspection.clear();txnMessage="New text saved as a new file. Everything else is unchanged.";
  }else{
    txnIntent.clear();txnInspection.clear();txnPath.clear();txnMessage="Result not confirmed. Nothing you had was changed. Open the safety note again, and look at any new file first.";
  }
  response.clear();message=draft==verified?"Your text is unchanged.":"Checking your text…";if(draft!=verified)debounce.start();emit changed();return;
 }
 if(discardHistoryResult&&historyRead(operation)){response.clear();process.setArguments({});if(draft!=verified)debounce.start();emit changed();return;}
 if(timedOut){if(historyRead(operation)){response.clear();process.setArguments({});historyInfo.clear();historyComparison.clear();historyPath.clear();historyMessage="Result not confirmed. Nothing you had was changed. The engine took too long. Look at any new file before you try again.";if(draft!=verified)debounce.start();}if(automatic)stopAutomatic("Copies stopped, because the last one was not confirmed. Look in the folder.");emit changed();return;}
 if(operation!="editor-open"&&pending!=draft&&!automatic&&!auxiliaryRead(operation)){validated=false;message="Checking your text…";debounce.start();emit changed();return;}
 QJsonParseError err;
 const auto doc=QJsonDocument::fromJson(response,&err);const auto obj=doc.object();
 if(historyRead(operation)){
  process.setArguments({});
  const bool good=code==0&&exit==QProcess::NormalExit&&response.size()<=6*1024*1024&&err.error==QJsonParseError::NoError&&doc.isObject()&&obj.value("version").toInt()==1;
  const auto expected=historyInfo.value("revision").toString();
  const bool signedRead=operation.endsWith("-signed");
  const bool signer=signedRead?signerValid(obj.value("signer"))&&obj.value("ancestry_verified").isBool()&&!obj.value("ancestry_verified").toBool():!obj.contains("signer");
  if(good&&operation.startsWith("editor-revision-inspect")&&obj.value("signature_verified").toBool()==signedRead&&signer&&(obj.value("encrypted").toBool()==operation.endsWith("-encrypted"))&&digestValid(obj.value("revision").toString())&&digestValid(obj.value("parent").toString())&&obj.value("bytes").isDouble()&&obj.value("lines").isDouble()&&(obj.value("newline").toString()=="LF"||obj.value("newline").toString()=="CRLF")){
   historyInfo=obj.toVariantMap();historyMessage=signedRead?"The signature matches the key you chose. The version before it is named, but not checked.":obj.value("encrypted").toBool()?"Opened. Who made it is not checked.":"Opened. Who made it is not checked.";
  }else if(good&&operation=="editor-revision-verify-history"&&chainValid(obj,chainExpected)){
   historyChain=obj.toVariantMap();historyMessage="Every version matches its signature and follows from the one before it.";
  }else if(good&&operation.startsWith("editor-revision-diff")&&(obj.value("encrypted").toBool()==operation.endsWith("-encrypted"))&&obj.value("left_revision").toString()==expected&&digestValid(obj.value("right_revision").toString())&&obj.value("identical").isBool()&&obj.value("left_changed_lines").isDouble()&&obj.value("right_changed_lines").isDouble()&&obj.value("rows").isArray()&&(obj.value("detail").toString()=="complete"||obj.value("detail").toString()=="summary-only")){
   historyComparison=obj.toVariantMap();historyMessage="Compared. Equal lines at the start and the end are left out.";
  }else if(good&&operation.startsWith("editor-revision-restore")&&(obj.value("plaintext").toBool()==operation.endsWith("-plaintext"))&&obj.value("restored").toBool()&&obj.value("revision").toString()==expected){
   historyMessage=operation.endsWith("-plaintext")?"Saved as a new file that anyone can read. The locked version is unchanged.":"Brought back as a new file. Your document is unchanged.";
  }else{
   historyInfo.clear();historyComparison.clear();historyPath.clear();
   historyMessage="Result not confirmed. Nothing you had was changed. Open the version again, and look at any new file before you try once more.";
  }
  response.clear();message=draft==verified?"Your text is unchanged.":"Checking your text…";if(draft!=verified)debounce.start();
  emit changed();return;
 }
 if(code!=0||exit!=QProcess::NormalExit||response.size()>6*1024*1024||err.error!=QJsonParseError::NoError||!doc.isObject()||obj.value("version").toInt()!=1){
  saveWanted=false;
  if(operation=="editor-open"||operation=="editor-preview"){validated=false;model.clear();}
  if(automatic){stopAutomatic("Copies stopped, because the last one was not confirmed. Look in the folder.");if(draft!=verified)debounce.start();}
  failure=(operation=="editor-save-as"||operation.startsWith("editor-revision-snapshot")||operation.startsWith("editor-checkpoint"))?(fresh?"Not saved. Your text is still here; look at the destination before you try again.":"Copy not confirmed. The original is unchanged. Look at any new file before you try again."):operation.startsWith("editor-recover")?"This copy could not be brought back. Your text is unchanged.":fresh?"This is not a valid GoreeMark document yet. Look at your last change and at the first line.":operation=="editor-open"?"This document can’t be opened here. It is not valid, or it changed while it was opened.":"This is not a valid GoreeMark document yet. Look at your last change and at the first line.";message.clear();emit changed();return;
 }
 if(operation.startsWith("editor-checkpoint")){
  if(!obj.value("saved").toBool()){if(automatic)stopAutomatic("Copies stopped, because the last one was not confirmed.");failure="Recovery copy not confirmed. Look at any new file before you try again.";emit changed();return;}
  if(automatic){
   ++autoCount;
   if(automaticEnabled()){
    autoLastDigest=QCryptographicHash::hash(pending.toUtf8(),QCryptographicHash::Sha256);
    if(autoCount>=16)stopAutomatic("Copies stopped after 16 of them. The copies you have stay.");
    else autoMessage=QString("%1 of 16 copies made.").arg(autoCount);
   }
   message="Locked recovery copy saved. Your document itself is not saved.";
   if(draft!=verified){validated=false;model.clear();debounce.start();}
   emit changed();return;
  }
  recoveryMessage=operation=="editor-checkpoint-encrypted"?"Locked recovery copy saved. Your document itself is not saved.":"Recovery copy saved. Your document itself is not saved.";message=recoveryMessage;if(draft!=verified)debounce.start();emit changed();return;
 }
 if(operation.startsWith("editor-recover")){
  if(obj.value("revision").toString()!=revision||!obj.value("source").isString()){
   failure="This copy belongs to another document, or to another version of this one. Your text is unchanged.";emit changed();return;
  }
  draft=obj.value("source").toString();recoveryMessage=operation=="editor-recover-encrypted"?"The locked copy is back in this window. Your file is unchanged.":"The copy is back in this window. Your file is unchanged.";validated=false;model.clear();message="Checking the text that came back…";emit restored(draft);debounce.start();emit changed();return;
 }
 if(operation.startsWith("editor-revision-snapshot")){
  if(!obj.value("saved").toBool()||obj.value("encrypted").toBool()!=operation.endsWith("-encrypted")||obj.value("parent").toString()!=revision||obj.value("revision").toString().size()!=64){
   failure="Version not confirmed. Look at any new file before you try again.";emit changed();return;
  }
  message=operation.endsWith("-encrypted")?"Locked version saved.":"Version saved.";emit changed();return;
 }
 if(operation=="editor-save-as"){
  auto bytes=pending.toUtf8();if(lineEnding=="CRLF")bytes.replace("\n","\r\n");
  const auto next=QString::fromLatin1(QCryptographicHash::hash(bytes,QCryptographicHash::Sha256).toHex());
  if(!obj.value("saved").toBool()||obj.value("previous_revision").toString()!=revision||obj.value("revision").toString()!=next||copyDestination.isEmpty()){
   failure="Copy not confirmed. You are still editing the original. Look at any new file before you try again.";emit changed();return;
  }
  path=copyDestination;revision=next;initial=pending;saved=pending;verified=pending;validated=true;
  recoveryMessage.clear();message=fresh?"Saved.":"Saved as a new file. You are editing the new file now.";fresh=false;
  // A new file of ours, so it can be saved from now on.
  fileSaveable=true;saveReason.clear();fileNow.clear();earlierTexts.clear();savedTime=double(QFileInfo(path).lastModified().toMSecsSinceEpoch());fileTime=savedTime;
  emit changed();emit savedNow();idle();return;
 }
 if(!obj.value("document").isObject()){failure="The engine’s answer was not valid. Try again.";validated=false;emit changed();return;}
 if(operation=="editor-open"){
  if(!obj.value("source").isString()||obj.value("revision").toString().size()!=64){failure="The engine’s answer was not valid. Try again.";emit changed();return;}
  lineEnding=obj.value("newline").toString();if(lineEnding!="LF"&&lineEnding!="CRLF"){failure="This document mixes line endings, so it can’t be edited here.";emit changed();return;}
  if(!obj.contains("document_id")||!identityValid(obj.value("document_id"))){failure="The engine’s answer was not valid. Try again.";emit changed();return;}
  docId=obj.value("document_id").toString();
  initial=obj.value("source").toString();draft=initial;saved=initial;revision=obj.value("revision").toString();loaded=true;
  const auto file=obj.value("file").toObject();fileSaveable=file.value("saveable").toBool();fileTime=file.value("modified").toDouble();
  savedTime=0;saveReason.clear();fileNow.clear();stoppedSave.clear();
  if(const auto stopped=obj.value("unfinished").toObject();digestValid(stopped.value("revision").toString())&&differenceValid(stopped.value("difference")))stoppedSave=stopped.toVariantMap();
 }
 model=obj.value("document").toObject().toVariantMap();verified=draft;validated=true;message=fresh?"Ready. This document is not saved yet.":!fileSaveable?"This file can’t be changed here. Save a copy to keep your changes.":dirty()?"Ready. Save updates this file.":"Ready.";
 if(operation=="editor-open")emit opened();
 emit changed();
 idle();
}
