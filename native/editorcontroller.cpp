#include "editorcontroller.h"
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
namespace {
bool replacement(const QString &op){return op=="editor-replace-local-with-receipt";}
bool transactionRead(const QString &op){return op=="editor-read-save-receipt"||op=="editor-inspect-interrupted-save"||op=="editor-recover-stage-copy";}
bool historyRead(const QString &op){return op.startsWith("editor-revision-inspect")||op.startsWith("editor-revision-diff")||op.startsWith("editor-revision-restore")||op=="editor-revision-verify-history";}
bool catalogOperation(const QString &op){return op.startsWith("editor-catalog-");}
bool identityCopy(const QString &op){return op=="editor-identity-copy";}
bool auxiliaryRead(const QString &op){return identityCopy(op)||historyRead(op)||transactionRead(op)||catalogOperation(op);}
}
EditorController::EditorController(QObject *parent):QObject(parent){
 autoTimer.setParent(this);
 autoTimer.setObjectName("automaticCheckpointTimer");
 autoTimer.setTimerType(Qt::PreciseTimer);
 connect(&autoTimer,&QTimer::timeout,this,&EditorController::automaticTick);
 deadline.setSingleShot(true);deadline.setInterval(5000);
 debounce.setSingleShot(true);debounce.setInterval(250);
 connect(&debounce,&QTimer::timeout,this,[this]{if(loaded&&!running&&!saveFence)launch("editor-preview");});
 connect(&deadline,&QTimer::timeout,this,[this]{stop("Engine timed out; inspect any requested copy before retry.");});
 connect(&process,&QProcess::readyReadStandardOutput,this,[this]{
  response+=process.readAllStandardOutput();
  if(response.size()>6*1024*1024)stop("Response limit exceeded.");
 });
 connect(&process,&QProcess::readyReadStandardError,this,[this]{process.readAllStandardError();});
 connect(&process,&QProcess::started,this,[this]{
  if(operation!="editor-open"&&!operation.startsWith("editor-recover")&&!auxiliaryRead(operation)){
   auto bytes=pending.toUtf8();
   if(process.write(bytes)!=bytes.size()){stop("Could not send draft.");return;}
  }
  process.closeWriteChannel();
 });
 connect(&process,&QProcess::errorOccurred,this,[this](QProcess::ProcessError e){
  if(e==QProcess::FailedToStart){deadline.stop();running=false;pendingCopyPath.clear();process.setArguments({});if(replacement(operation)){fenceReplacement();emit changed();return;}if(catalogOperation(operation)){catalogInfo.clear();catalogPath.clear();catalogExpectedNames.clear();catalogMatches=false;catalogMessage="Catalog engine unavailable. Inspect any requested destination before retry.";if(draft!=verified)debounce.start();}else if(transactionRead(operation)){txnIntent.clear();txnInspection.clear();txnPath.clear();txnMessage="Transaction engine unavailable.";if(draft!=verified)debounce.start();}else if(identityCopy(operation)){identityChange.clear();identityMessage="Engine unavailable. No copy confirmed; the original is unchanged.";}else if(historyRead(operation)){historyInfo.clear();historyComparison.clear();historyPath.clear();historyMessage="History engine unavailable.";}else validated=false;failure="Engine unavailable.";if(autoOperation){autoOperation=false;stopAutomatic("Automatic recovery stopped: engine unavailable.");}emit changed();}
 });
 connect(&process,qOverload<int,QProcess::ExitStatus>(&QProcess::finished),this,&EditorController::finish);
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
void EditorController::update(const QString &text){
 if(!loaded||text==draft)return;
 draft=text;recoveryMessage.clear();validated=false;failure.clear();message=saveFence?"Draft changed; replacement unresolved. Preserve a recovery copy.":"Draft changed; validating…";model.clear();emit changed();if(!saveFence)debounce.start();
}
void EditorController::saveAs(const QString &destination){
 if(!valid())return;
 if(!QFileInfo(destination).isAbsolute()||!destination.endsWith(".gmd")){failure="Choose a new absolute .gmd destination.";emit changed();return;}
 // The engine never replaces a file either. Saying it here keeps the draft ready for another name.
 if(const QFileInfo there(destination);fresh&&(there.exists()||there.isSymLink())){failure="“"+there.fileName()+"” already exists. Choose another name. Nothing was changed.";emit changed();return;}
 pendingCopyPath=destination;
 if(automaticEnabled())stopAutomatic("Automatic recovery stopped for document change. Existing copies retained.");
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
  historyMessage="Choose a trusted local .gmdrev record.";emit changed();return;
 }
 historyPath=record.toLocalFile();historyMessage="Inspecting selected revision…";
 debounce.stop();launch("editor-revision-inspect",historyPath);
}
void EditorController::inspectSignedRevision(const QUrl &record,const QUrl &signature,const QUrl &trustedKey){
 if(!loaded||running)return;
 clearHistory();
 if(!localUrl(record)||!localUrl(signature)||!localUrl(trustedKey)||!trustedFile(record.toLocalFile())||!record.toLocalFile().endsWith(".gmdrev")||!trustedFile(signature.toLocalFile())||!trustedFile(trustedKey.toLocalFile())){
  historyMessage="Choose a local .gmdrev record, its signature and a public key you trust.";emit changed();return;
 }
 historyPath=record.toLocalFile();historyMessage="Verifying revision signature…";debounce.stop();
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
   historyMessage="Choose a local .gmdrev record, signature and trusted public key for every entry.";emit changed();return;
  }
  args<<record.toLocalFile()<<signature.toLocalFile()<<key.toLocalFile();
 }
 if(records.isEmpty()||records.size()>32){historyMessage="Choose 1–32 signed revisions, oldest first.";emit changed();return;}
 chainExpected=int(records.size());historyMessage="Verifying signed history…";debounce.stop();
 const auto first=args.takeFirst();launch("editor-revision-verify-history",first,args);
}
void EditorController::clearIdentity(){identityMessage.clear();emit changed();}
void EditorController::saveIdentityCopy(const QUrl &destination,const QString &change){
 if(!valid())return;
 if(dirty()){identityMessage="Save your changes first. The copy is made from the saved document.";emit changed();return;}
 const auto output=destination.toLocalFile();
 const bool allowed=docId.isEmpty()?change=="assign":change=="renew"||change=="remove";
 if(!allowed||!localUrl(destination)||!QFileInfo(output).isAbsolute()||!output.endsWith(".gmd")||output==path){
  identityMessage="Choose an available change and a new local .gmd file.";emit changed();return;
 }
 identityChange=change;identityMessage="Saving a new copy…";debounce.stop();
 launch("editor-identity-copy",path,{revision,output,change});
}
void EditorController::compareRevision(const QUrl &record){
 if(!loaded||running||historyInfo.isEmpty()||historyInfo.value("encrypted").toBool())return;
 historyComparison.clear();
 if(!localUrl(record)||!trustedFile(record.toLocalFile())||!record.toLocalFile().endsWith(".gmdrev")){
  historyMessage="Choose another trusted local .gmdrev record.";emit changed();return;
 }
 historyMessage="Comparing selected revisions…";debounce.stop();
 launch("editor-revision-diff",historyPath,{record.toLocalFile()});
}
void EditorController::restoreRevision(const QUrl &destination){
 if(!loaded||running||historyInfo.isEmpty()||historyInfo.value("encrypted").toBool())return;
 if(!localUrl(destination)||!QFileInfo(destination.toLocalFile()).isAbsolute()||!destination.toLocalFile().endsWith(".gmd")){
  historyMessage="Choose a new local .gmd destination.";emit changed();return;
 }
 historyMessage="Restoring selected revision to a new copy…";debounce.stop();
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
  failure="Choose a new local encrypted revision and valid unique public recipients.";emit changed();return;
 }
 debounce.stop();launch("editor-revision-snapshot-encrypted",destination.toLocalFile(),keys);
}
void EditorController::inspectEncryptedRevision(const QUrl &record,const QUrl &identity){
 if(!loaded||running)return;
 clearHistory();
 if(!localUrl(record)||!localUrl(identity)||!trustedFile(record.toLocalFile())||!record.toLocalFile().endsWith(".gmdrev.age")||!trustedFile(identity.toLocalFile())){
  historyMessage="Choose a local encrypted revision and private regular identity.";emit changed();return;
 }
 historyPath=record.toLocalFile();historyMessage="Inspecting encrypted revision…";debounce.stop();
 launch("editor-revision-inspect-encrypted",historyPath,{identity.toLocalFile()});
}
void EditorController::compareEncryptedRevision(const QUrl &record,const QUrl &leftIdentity,const QUrl &rightIdentity){
 if(!loaded||running||!historyInfo.value("encrypted").toBool())return;
 historyComparison.clear();
 if(!localUrl(record)||!localUrl(leftIdentity)||!localUrl(rightIdentity)||!trustedFile(record.toLocalFile())||!record.toLocalFile().endsWith(".gmdrev.age")||!trustedFile(leftIdentity.toLocalFile())||!trustedFile(rightIdentity.toLocalFile())){
  historyMessage="Choose a local encrypted revision and both private identities.";emit changed();return;
 }
 historyMessage="Comparing encrypted revisions…";debounce.stop();
 launch("editor-revision-diff-encrypted",historyPath,{leftIdentity.toLocalFile(),record.toLocalFile(),rightIdentity.toLocalFile()});
}
void EditorController::exportEncryptedRevisionPlaintext(const QUrl &destination,const QUrl &identity){
 if(!loaded||running||!historyInfo.value("encrypted").toBool())return;
 if(!localUrl(destination)||!localUrl(identity)||!trustedFile(identity.toLocalFile())||!QFileInfo(destination.toLocalFile()).isAbsolute()||!destination.toLocalFile().endsWith(".gmd")){
  historyMessage="Choose a new plaintext .gmd destination and private identity.";emit changed();return;
 }
 historyMessage="Exporting explicit plaintext copy…";debounce.stop();
 launch("editor-revision-restore-plaintext",historyPath,{identity.toLocalFile(),historyInfo.value("revision").toString(),destination.toLocalFile()});
}
void EditorController::clearCatalog(){
 if(running&&catalogOperation(operation))discardCatalogResult=true;
 catalogInfo.clear();catalogPath.clear();catalogExpectedNames.clear();catalogMatches=false;catalogMessage.clear();emit changed();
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
  catalogMessage="Choose a new local .gmdcat and 1–32 plaintext revision records.";emit changed();return;
 }
 QStringList paths,names;
 if(!catalogRecords(output,records,".gmdrev",paths,names)){
  catalogMessage="Choose distinct trusted plaintext revision files in the catalog directory.";emit changed();return;
 }
 catalogExpectedNames=names;catalogPath=output;catalogMessage="Creating explicit revision catalog…";debounce.stop();
 launch("editor-catalog-create",output,paths);
}
void EditorController::inspectCatalog(const QUrl &record){
 if(!loaded||running)return;
 clearCatalog();
 if(!localUrl(record)||!trustedFile(record.toLocalFile())||!record.toLocalFile().endsWith(".gmdcat")){
  catalogMessage="Choose a trusted local .gmdcat catalog.";emit changed();return;
 }
 catalogPath=record.toLocalFile();catalogMessage="Reading catalog metadata only…";debounce.stop();
 launch("editor-catalog-inspect",catalogPath);
}
void EditorController::verifyCatalog(){
 if(!loaded||running||catalogInfo.isEmpty()||catalogInfo.value("encrypted").toBool())return;
 catalogMatches=false;catalogMessage="Verifying explicitly listed revision records…";debounce.stop();
 launch("editor-catalog-verify",catalogPath,{catalogInfo.value("catalog_sha256").toString()});
}
void EditorController::createEncryptedCatalog(const QUrl &destination,const QVariantList &records,const QUrl &recordIdentity,const QString &recipient){
 if(!loaded||running)return;
 clearCatalog();
 const auto output=destination.toLocalFile();
 const auto keys=validRecipients(recipient);
 if(!localUrl(destination)||!QFileInfo(output).isAbsolute()||!output.endsWith(".gmdcat.age")||records.isEmpty()||records.size()>32
  ||!localUrl(recordIdentity)||!trustedFile(recordIdentity.toLocalFile())||keys.size()!=1){
  catalogMessage="Choose a new local .gmdcat.age, 1–32 encrypted records, their private identity and exactly one public catalog recipient.";emit changed();return;
 }
 QStringList paths,names;
 if(!catalogRecords(output,records,".gmdrev.age",paths,names)){
  catalogMessage="Choose distinct trusted encrypted revision files in the catalog directory.";emit changed();return;
 }
 catalogMessage="Creating encrypted revision catalog…";debounce.stop();
 launch("editor-catalog-create-encrypted",output,QStringList{recordIdentity.toLocalFile(),keys.constFirst()}+paths);
}
void EditorController::inspectEncryptedCatalog(const QUrl &record,const QUrl &catalogIdentity){
 if(!loaded||running)return;
 clearCatalog();
 if(!localUrl(record)||!localUrl(catalogIdentity)||!trustedFile(record.toLocalFile())||!record.toLocalFile().endsWith(".gmdcat.age")||!trustedFile(catalogIdentity.toLocalFile())){
  catalogMessage="Choose a trusted local .gmdcat.age catalog and its private identity.";emit changed();return;
 }
 catalogPath=record.toLocalFile();catalogMessage="Decrypting catalog metadata only…";debounce.stop();
 launch("editor-catalog-inspect-encrypted",catalogPath,{catalogIdentity.toLocalFile()});
}
void EditorController::verifyEncryptedCatalog(const QUrl &catalogIdentity,const QUrl &recordIdentity){
 if(!loaded||running||!catalogInfo.value("encrypted").toBool())return;
 catalogMatches=false;
 if(!localUrl(catalogIdentity)||!localUrl(recordIdentity)||!trustedFile(catalogIdentity.toLocalFile())||!trustedFile(recordIdentity.toLocalFile())){
  catalogMessage="Choose private regular identities for the catalog and its records.";emit changed();return;
 }
 catalogMessage="Verifying listed encrypted revision records…";debounce.stop();
 launch("editor-catalog-verify-encrypted",catalogPath,{catalogInfo.value("catalog_sha256").toString(),catalogIdentity.toLocalFile(),recordIdentity.toLocalFile()});
}
void EditorController::clearTransaction(){
 if(running&&transactionRead(operation))discardTxnResult=true;
 txnIntent.clear();txnInspection.clear();txnPath.clear();txnMessage.clear();emit changed();
}
void EditorController::readReceipt(const QUrl &receipt){
 if(!loaded||running)return;
 clearTransaction();
 if(!localUrl(receipt)||!trustedFile(receipt.toLocalFile())||!receipt.toLocalFile().endsWith(".gmdtxn")){
  txnMessage="Choose a trusted local .gmdtxn receipt.";emit changed();return;
 }
 txnPath=receipt.toLocalFile();txnMessage="Reading intent receipt…";debounce.stop();
 launch("editor-read-save-receipt",txnPath);
}
void EditorController::inspectReceiptFiles(){
 if(!loaded||running||txnIntent.isEmpty())return;
 txnInspection.clear();txnMessage="Inspecting explicitly confirmed receipt filenames…";debounce.stop();
 const QDir parent=QFileInfo(txnPath).absoluteDir();
 launch("editor-inspect-interrupted-save",parent.filePath(txnIntent.value("source").toString()),
  {txnIntent.value("before").toString(),txnIntent.value("after").toString(),parent.filePath(txnIntent.value("backup").toString()),parent.filePath(txnIntent.value("stage").toString())});
}
void EditorController::recoverReceiptCopy(const QUrl &destination,bool useBackup){
 if(!loaded||running||txnIntent.isEmpty()||txnInspection.isEmpty())return;
 const auto state=[this](const QString &key){return txnInspection.value(key).toMap().value("state").toString();};
 if(state("stage")!="candidate"||state(useBackup?"backup":"source")!="original")return;
 if(!localUrl(destination)||!QFileInfo(destination.toLocalFile()).isAbsolute()||!destination.toLocalFile().endsWith(".gmd")){
  txnMessage="Choose a new private plaintext .gmd copy.";emit changed();return;
 }
 txnMessage="Recovering selected candidate into a new copy…";debounce.stop();
 const QDir parent=QFileInfo(txnPath).absoluteDir();
 launch("editor-recover-stage-copy",txnPath,{txnIntent.value("record_sha256").toString(),
  parent.filePath(txnIntent.value(useBackup?"backup":"source").toString()),
  parent.filePath(txnIntent.value("stage").toString()),destination.toLocalFile()});
}
void EditorController::fenceReplacement(){
 saveFence=true;validated=false;model.clear();debounce.stop();
 if(automaticEnabled())stopAutomatic("Automatic recovery stopped: replacement outcome uncertain.");
 failure="Replacement not confirmed. Preserve draft and inspect source, backup and receipt. Reopen only after reconciliation.";
 message.clear();
}
void EditorController::replaceLocalConfirmed(const QUrl &backup,const QUrl &receipt,bool acknowledged){
 if(!acknowledged||!valid()||!dirty())return;
 const auto b=backup.toLocalFile(),r=receipt.toLocalFile();
 const auto parent=QFileInfo(path).absolutePath();
 if(!localUrl(backup)||!localUrl(receipt)||!QFileInfo(b).isAbsolute()||!QFileInfo(r).isAbsolute()
 ||QFileInfo(b).absolutePath()!=parent||QFileInfo(r).absolutePath()!=parent
 ||!b.endsWith(".gmd")||!r.endsWith(".gmdtxn")||b==path){
  failure="Choose new backup and receipt in the document's private directory.";emit changed();return;
 }
 if(automaticEnabled())stopAutomatic("Automatic recovery stopped for revision change. Existing copies retained.");
 debounce.stop();launch("editor-replace-local-with-receipt",b,{r});
}
void EditorController::snapshotUrl(const QUrl &destination){
 if(!valid())return;
 if(!localUrl(destination)||!QFileInfo(destination.toLocalFile()).isAbsolute()||!destination.toLocalFile().endsWith(".gmdrev")){
  failure="Choose a new local .gmdrev destination.";emit changed();return;
 }
 debounce.stop();launch("editor-revision-snapshot",destination.toLocalFile());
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
 const auto keys=validRecipients(recipients);
 if(keys.isEmpty()){failure="Invalid or duplicate age recipient.";emit changed();return;}
 debounce.stop();launch("editor-checkpoint-encrypted",destination,keys);
}
void EditorController::restoreEncrypted(const QString &recovery,const QString &identity){
 if(!loaded||running)return;
 if(!trustedFile(recovery)||!recovery.endsWith(".gmdrecover.age")||!trustedFile(identity)){
  failure="Choose a trusted encrypted recovery file and private regular identity file.";emit changed();return;
 }
 debounce.stop();launch("editor-recover-encrypted",recovery,{identity});
}
void EditorController::enableAutomatic(const QUrl &directory,const QString &recipients,int seconds){
 if(!loaded||running||automaticEnabled()||saveFence)return;
 const auto keys=validRecipients(recipients);
 if(!localUrl(directory)||!trustedDirectory(directory.toLocalFile())||keys.isEmpty()||seconds<10||seconds>300){
  autoMessage="Automatic recovery not enabled: choose a trusted local directory, valid recipients and 10–300 seconds.";emit changed();return;
 }
 autoDirectory=directory.toLocalFile();autoRecipients=keys;autoLastDigest.clear();autoCount=0;
 autoMessage="Automatic encrypted recovery enabled. At most 16 new copies; no automatic deletion.";
 autoTimer.start(seconds*1000);emit changed();
}
void EditorController::stopAutomatic(const QString &notice){
 autoTimer.stop();autoDirectory.clear();autoRecipients.clear();autoLastDigest.clear();autoMessage=notice;emit changed();
}
void EditorController::disableAutomatic(){
 if(automaticEnabled())stopAutomatic("Automatic recovery disabled. Existing recovery copies are retained.");
}
void EditorController::automaticTick(){
 if(!automaticEnabled()||!loaded||running||!dirty())return;
 const auto bytes=draft.toUtf8();
 if(bytes.size()>256*1024||QString::fromUtf8(bytes)!=draft){stopAutomatic("Automatic recovery stopped: draft exceeds safe limits.");return;}
 const auto digest=QCryptographicHash::hash(bytes,QCryptographicHash::Sha256);
 if(digest==autoLastDigest)return;
 if(!trustedDirectory(autoDirectory)){stopAutomatic("Automatic recovery stopped: selected directory unavailable.");return;}
 if(autoCount>=16){stopAutomatic("Automatic recovery stopped at the 16-copy limit.");return;}
 const auto destination=QDir(autoDirectory).filePath("checkpoint-"+QUuid::createUuid().toString(QUuid::WithoutBraces)+".gmdrecover.age");
 debounce.stop();
 autoOperation=true;
 launch("editor-checkpoint-encrypted",destination,autoRecipients);
 if(!running&&autoOperation){autoOperation=false;stopAutomatic("Automatic recovery stopped: draft rejected.");}
}
void EditorController::launch(const QString &op,const QString &destination,const QStringList &extra){
 if(running)return;
 // These need the original file, and a new document has none before its first save.
 if(fresh&&(replacement(op)||identityCopy(op)||op.startsWith("editor-revision-snapshot"))){failure="Save the document first.";emit changed();return;}
 if(op!="editor-open"&&!op.startsWith("editor-recover")&&!auxiliaryRead(op)&&(draft.toUtf8().size()>256*1024||QString::fromUtf8(draft.toUtf8())!=draft)){
  validated=false;failure="Draft exceeds byte limit or is not valid Unicode.";emit changed();return;
 }
 discardHistoryResult=false;discardTxnResult=false;discardCatalogResult=false;if(historyRead(op))historyChain.clear();operation=op;pending=draft;response.clear();timedOut=false;running=true;failure.clear();message="Working…";emit changed();
 QStringList args;
 if(op.startsWith("editor-checkpoint"))args={op,revision,destination};
 else if(op.startsWith("editor-recover")||auxiliaryRead(op))args={op,destination};
 else if(fresh)args=op=="editor-open"?QStringList{"editor-new"}:op=="editor-save-as"?QStringList{"editor-new-save",destination}:QStringList{"editor-new-preview"};
 else {args={op,path};if(op!="editor-open")args<<revision;if(op=="editor-save-as"||replacement(op)||op.startsWith("editor-revision-snapshot"))args<<destination;}
 args.append(extra);
 QProcessEnvironment env;env.insert("LANG","C.UTF-8");process.setProcessEnvironment(env);
 process.setProgram(engine);process.setArguments(args);process.start();deadline.start();
}
void EditorController::stop(const QString &why){
 timedOut=true;if(!auxiliaryRead(operation)){validated=false;model.clear();}failure=why;process.kill();emit changed();
}
void EditorController::finish(int code,QProcess::ExitStatus exit){
 deadline.stop();running=false;response+=process.readAllStandardOutput();
 QString copyDestination;copyDestination.swap(pendingCopyPath);
 const bool automatic=autoOperation;autoOperation=false;
 if(replacement(operation)){
  process.setArguments({});
  QJsonParseError err;const auto doc=QJsonDocument::fromJson(response,&err);const auto obj=doc.object();
  auto bytes=pending.toUtf8();if(lineEnding=="CRLF")bytes.replace("\n","\r\n");
  const auto next=QString::fromLatin1(QCryptographicHash::hash(bytes,QCryptographicHash::Sha256).toHex());
  const bool good=!timedOut&&code==0&&exit==QProcess::NormalExit&&response.size()<=65536&&err.error==QJsonParseError::NoError&&doc.isObject()&&obj.value("version").toInt()==1
    &&obj.value("saved").toBool()&&obj.value("backup_verified").toBool()&&obj.value("receipt_published").toBool()
    &&obj.value("previous_revision").toString()==revision&&obj.value("revision").toString()==next&&next!=revision&&pending==draft;
  response.clear();
  if(!good){fenceReplacement();emit changed();return;}
  revision=next;initial=pending;saved=pending;verified=pending;validated=true;
  recoveryMessage.clear();message="Replacement, backup and receipt verified. Editing new revision.";
  emit changed();return;
 }
 if(identityCopy(operation)){
  process.setArguments({});
  const auto change=identityChange;identityChange.clear();
  QJsonParseError err;const auto doc=QJsonDocument::fromJson(response,&err);const auto obj=doc.object();const auto id=obj.value("document_id");
  const bool good=!timedOut&&code==0&&exit==QProcess::NormalExit&&response.size()<=65536&&err.error==QJsonParseError::NoError&&doc.isObject()&&obj.value("version").toInt()==1&&obj.value("saved").toBool()
   &&obj.value("previous_revision").toString()==revision&&digestValid(obj.value("revision").toString())&&obj.value("revision").toString()!=revision
   &&identityValid(id)&&(change=="remove"?id.isNull():id.isString()&&id.toString()!=docId);
  identityMessage=!good?"New copy not confirmed. The original is unchanged; inspect the destination before retry."
   :change=="remove"?QString("New copy saved without a document ID. You are still editing the original.")
   :"New copy saved with ID "+id.toString()+". You are still editing the original.";
  response.clear();message="Current document unchanged.";if(draft!=verified&&!saveFence)debounce.start();emit changed();return;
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
   catalogMessage="New encrypted catalog saved. Inspect it with the catalog identity to confirm you can open it; sender and ancestry not authenticated.";
  }else if(good&&manifestGood&&((operation=="editor-catalog-create"&&obj.value("saved").toBool()&&names==expectedNames)||((operation=="editor-catalog-inspect"||operation=="editor-catalog-inspect-encrypted")&&obj.value("records_verified").isBool()&&!obj.value("records_verified").toBool()))){
   catalogInfo=manifest.toVariantMap();catalogInfo.insert("encrypted",sealed);catalogMatches=false;catalogMessage=sealed?"Encrypted catalog metadata validated. Listed records not opened; sender and ancestry not authenticated.":operation=="editor-catalog-create"?"New catalog saved. Verify listed records explicitly; ancestry not authenticated.":"Catalog metadata validated. Listed records not opened; ancestry not authenticated.";
  }else if(good&&(operation=="editor-catalog-verify"||operation=="editor-catalog-verify-encrypted")&&catalogInfo.value("encrypted").toBool()==sealed&&obj.value("records_verified").toBool()&&obj.value("catalog_sha256").toString()==catalogInfo.value("catalog_sha256").toString()&&obj.value("count").toInt()==catalogInfo.value("entries").toList().size()){
   catalogMatches=true;catalogMessage=sealed?"Listed encrypted records matched during verification. Sender and ancestry not authenticated.":"Listed records matched during verification. Ancestry not authenticated.";
  }else{
   catalogInfo.clear();catalogPath.clear();catalogMatches=false;catalogMessage="Catalog operation not confirmed. Reinspect the catalog and any requested destination before retry.";
  }
  catalogExpectedNames.clear();response.clear();message=saveFence?"Replacement unresolved. Preserve a recovery copy.":draft==verified?"Current draft unchanged.":"Draft changed; validating…";
  if(draft!=verified&&!saveFence){debounce.start();}emit changed();return;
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
    txnIntent=intent.toVariantMap();txnMessage="Intent validated. Verify its origin and filenames before inspection; completion is not established.";
  }else if(good&&operation=="editor-inspect-interrupted-save"&&noProof("provenance_verified")&&noProof("durability_verified")&&stateValid(obj.value("source"))&&stateValid(obj.value("backup"))&&stateValid(obj.value("stage"))){
    txnInspection=obj.toVariantMap();txnMessage="Observed byte states only; neither provenance nor durability verified.";
  }else if(good&&operation=="editor-recover-stage-copy"&&obj.value("recovered").toBool()&&noProof("provenance_verified")&&noProof("transaction_completion_verified")
   &&obj.value("revision").toString()==txnIntent.value("after").toString()&&obj.value("receipt_record_sha256").toString()==txnIntent.value("record_sha256").toString()){
    txnInspection.clear();txnMessage="Recovery copy verified. Existing inputs and current draft preserved.";
  }else{
    txnIntent.clear();txnInspection.clear();txnPath.clear();txnMessage="Transaction operation not confirmed. Reinspect receipt and any requested destination before retry.";
  }
  response.clear();message=draft==verified?"Current draft unchanged.":"Draft changed; validating…";if(draft!=verified)debounce.start();emit changed();return;
 }
 if(discardHistoryResult&&historyRead(operation)){response.clear();process.setArguments({});if(draft!=verified)debounce.start();emit changed();return;}
 if(timedOut){if(historyRead(operation)){response.clear();process.setArguments({});historyInfo.clear();historyComparison.clear();historyPath.clear();historyMessage="History operation uncertain. Inspect any requested destination before retry.";if(draft!=verified)debounce.start();}if(automatic)stopAutomatic("Automatic recovery stopped: outcome uncertain. Inspect the selected directory.");emit changed();return;}
 if(operation!="editor-open"&&pending!=draft&&!automatic&&!auxiliaryRead(operation)){validated=false;message="Draft changed; validating…";debounce.start();emit changed();return;}
 QJsonParseError err;
 const auto doc=QJsonDocument::fromJson(response,&err);const auto obj=doc.object();
 if(historyRead(operation)){
  process.setArguments({});
  const bool good=code==0&&exit==QProcess::NormalExit&&response.size()<=6*1024*1024&&err.error==QJsonParseError::NoError&&doc.isObject()&&obj.value("version").toInt()==1;
  const auto expected=historyInfo.value("revision").toString();
  const bool signedRead=operation.endsWith("-signed");
  const bool signer=signedRead?signerValid(obj.value("signer"))&&obj.value("ancestry_verified").isBool()&&!obj.value("ancestry_verified").toBool():!obj.contains("signer");
  if(good&&operation.startsWith("editor-revision-inspect")&&obj.value("signature_verified").toBool()==signedRead&&signer&&(obj.value("encrypted").toBool()==operation.endsWith("-encrypted"))&&digestValid(obj.value("revision").toString())&&digestValid(obj.value("parent").toString())&&obj.value("bytes").isDouble()&&obj.value("lines").isDouble()&&(obj.value("newline").toString()=="LF"||obj.value("newline").toString()=="CRLF")){
   historyInfo=obj.toVariantMap();historyMessage=signedRead?"Signature verified with the key you selected. The recorded parent is a signed claim, not a checked link.":obj.value("encrypted").toBool()?"Encrypted revision validated. Sender not authenticated.":"Selected revision validated. Plaintext record; not authenticated.";
  }else if(good&&operation=="editor-revision-verify-history"&&chainValid(obj,chainExpected)){
   historyChain=obj.toVariantMap();historyMessage="Every signature and link verified with the keys you selected. Signing times and missing or newer revisions are not checked.";
  }else if(good&&operation.startsWith("editor-revision-diff")&&(obj.value("encrypted").toBool()==operation.endsWith("-encrypted"))&&obj.value("left_revision").toString()==expected&&digestValid(obj.value("right_revision").toString())&&obj.value("identical").isBool()&&obj.value("left_changed_lines").isDouble()&&obj.value("right_changed_lines").isDouble()&&obj.value("rows").isArray()&&(obj.value("detail").toString()=="complete"||obj.value("detail").toString()=="summary-only")){
   historyComparison=obj.toVariantMap();historyMessage="Comparison verified. Unchanged outer lines omitted; large changes show summary only.";
  }else if(good&&operation.startsWith("editor-revision-restore")&&(obj.value("plaintext").toBool()==operation.endsWith("-plaintext"))&&obj.value("restored").toBool()&&obj.value("revision").toString()==expected){
   historyMessage=operation.endsWith("-plaintext")?"Plaintext export verified. Current draft and encrypted record preserved.":"Historical revision restored to new copy. Current draft and original preserved.";
  }else{
   historyInfo.clear();historyComparison.clear();historyPath.clear();
   historyMessage="History operation not confirmed. Reinspect the record; inspect any requested destination before retry.";
  }
  response.clear();if(draft!=verified)debounce.start();
  emit changed();return;
 }
 if(code!=0||exit!=QProcess::NormalExit||response.size()>6*1024*1024||err.error!=QJsonParseError::NoError||!doc.isObject()||obj.value("version").toInt()!=1){
  if(operation=="editor-open"||operation=="editor-preview"||operation=="editor-save-as"){validated=false;model.clear();}
  if(automatic){stopAutomatic("Automatic recovery stopped: copy not confirmed. Inspect the selected directory.");if(draft!=verified)debounce.start();}
  failure=(operation=="editor-save-as"||operation.startsWith("editor-revision-snapshot")||operation.startsWith("editor-checkpoint"))?(fresh?"Not saved. Your text is still here; look at the destination before you try again.":"Copy not confirmed. Original preserved; inspect destination before retry."):operation.startsWith("editor-recover")?"Recovery rejected. Current draft preserved.":fresh?"This is not a valid GoreeMark document yet. Look at your last change and at the first line.":operation=="editor-open"?"Draft rejected or original revision changed.":"This is not a valid GoreeMark document yet, or its file changed on disk. Look at your last change and at the first line.";message.clear();emit changed();return;
 }
 if(operation.startsWith("editor-checkpoint")){
  if(!obj.value("saved").toBool()){if(automatic)stopAutomatic("Automatic recovery stopped: copy not confirmed.");failure="Recovery copy not confirmed; inspect destination.";emit changed();return;}
  if(automatic){
   ++autoCount;
   if(automaticEnabled()){
    autoLastDigest=QCryptographicHash::hash(pending.toUtf8(),QCryptographicHash::Sha256);
    if(autoCount>=16)stopAutomatic("Automatic recovery stopped at the 16-copy limit. Existing copies retained.");
    else autoMessage=QString("Automatic encrypted recovery: %1 of 16 copies verified.").arg(autoCount);
   }
   message="Encrypted checkpoint verified. Draft is not a saved document.";
   if(draft!=verified){validated=false;model.clear();debounce.start();}
   emit changed();return;
  }
  recoveryMessage=operation=="editor-checkpoint-encrypted"?"Encrypted recovery copy verified for this draft. Not a saved document.":"Recovery copy verified for this draft. Not a saved document.";message=recoveryMessage;if(draft!=verified)debounce.start();emit changed();return;
 }
 if(operation.startsWith("editor-recover")){
  if(obj.value("revision").toString()!=revision||!obj.value("source").isString()){
   failure="Recovery belongs to a different source revision. Current draft preserved.";emit changed();return;
  }
  draft=obj.value("source").toString();recoveryMessage=operation=="editor-recover-encrypted"?"Encrypted recovery draft restored; no document overwritten.":"Recovery draft restored; no document overwritten.";validated=false;model.clear();message="Recovered draft; validating…";emit restored(draft);debounce.start();emit changed();return;
 }
 if(operation.startsWith("editor-revision-snapshot")){
  if(!obj.value("saved").toBool()||obj.value("encrypted").toBool()!=operation.endsWith("-encrypted")||obj.value("parent").toString()!=revision||obj.value("revision").toString().size()!=64){
   failure="Revision snapshot not confirmed; inspect destination.";emit changed();return;
  }
  message=operation.endsWith("-encrypted")?"Encrypted revision snapshot verified. Draft is not a saved document.":"Revision snapshot verified. Draft is not a saved document.";emit changed();return;
 }
 if(operation=="editor-save-as"){
  auto bytes=pending.toUtf8();if(lineEnding=="CRLF")bytes.replace("\n","\r\n");
  const auto next=QString::fromLatin1(QCryptographicHash::hash(bytes,QCryptographicHash::Sha256).toHex());
  if(!obj.value("saved").toBool()||obj.value("previous_revision").toString()!=revision||obj.value("revision").toString()!=next||copyDestination.isEmpty()){
   validated=false;failure="Copy not confirmed. Original binding retained; inspect destination before retry.";emit changed();return;
  }
  path=copyDestination;revision=next;initial=pending;saved=pending;verified=pending;validated=true;
  recoveryMessage.clear();message=fresh?"Document saved and verified.":"New copy saved and verified. Editing the new copy; original preserved.";fresh=false;emit changed();return;
 }
 if(!obj.value("document").isObject()){failure="Invalid preview response.";validated=false;emit changed();return;}
 if(operation=="editor-open"){
  if(!obj.value("source").isString()||obj.value("revision").toString().size()!=64){failure="Invalid source response.";emit changed();return;}
  lineEnding=obj.value("newline").toString();if(lineEnding!="LF"&&lineEnding!="CRLF"){failure="Unsupported source newline convention.";emit changed();return;}
  if(!obj.contains("document_id")||!identityValid(obj.value("document_id"))){failure="Invalid source response.";emit changed();return;}
  docId=obj.value("document_id").toString();
  initial=obj.value("source").toString();draft=initial;saved=initial;revision=obj.value("revision").toString();loaded=true;
 }
 model=obj.value("document").toObject().toVariantMap();verified=draft;validated=true;message=fresh?"Valid draft · not saved yet":"Valid draft · save a new copy";
 if(operation=="editor-open")emit opened();
 emit changed();
}
