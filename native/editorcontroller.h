#pragma once
#include <QObject>
#include <QProcess>
#include <QTimer>
#include <QVariantMap>
#include <QUrl>
#include <QStringList>
class EditorController final:public QObject{
 Q_OBJECT
 Q_PROPERTY(QString source READ source NOTIFY changed)
 Q_PROPERTY(QString newline READ newline NOTIFY opened)
 Q_PROPERTY(QVariantMap documentModel READ documentModel NOTIFY changed)
 Q_PROPERTY(QString error READ error NOTIFY changed)
 Q_PROPERTY(QString trust READ trust CONSTANT)
 Q_PROPERTY(int selected READ selected CONSTANT)
 Q_PROPERTY(bool ready READ ready CONSTANT)
 Q_PROPERTY(bool busy READ busy NOTIFY changed)
 Q_PROPERTY(bool locked READ locked NOTIFY changed)
 Q_PROPERTY(bool openedSource READ openedSource NOTIFY opened)
 Q_PROPERTY(bool valid READ valid NOTIFY changed)
 Q_PROPERTY(bool dirty READ dirty NOTIFY changed)
 // Ordinary Save: what this file allows, and what the last try found.
 Q_PROPERTY(bool saveable READ saveable NOTIFY changed)
 Q_PROPERTY(bool canSave READ canSave NOTIFY changed)
 Q_PROPERTY(bool saveWaiting READ saveWaiting NOTIFY changed)
 Q_PROPERTY(double savedAt READ savedAt NOTIFY changed)
 Q_PROPERTY(double fileModified READ fileModified NOTIFY changed)
 Q_PROPERTY(QString saveProblem READ saveProblem NOTIFY changed)
 Q_PROPERTY(QVariantMap changedFile READ changedFile NOTIFY changed)
 Q_PROPERTY(QVariantMap unfinished READ unfinished NOTIFY changed)
 // The texts from before the last saves.
 Q_PROPERTY(bool keepEarlier READ keepEarlier WRITE setKeepEarlier NOTIFY changed)
 Q_PROPERTY(QVariantList earlier READ earlier NOTIFY changed)
 Q_PROPERTY(QString earlierFolder READ earlierFolder NOTIFY changed)
 Q_PROPERTY(QVariantMap earlierText READ earlierText NOTIFY changed)
 Q_PROPERTY(bool earlierProblem READ earlierProblem NOTIFY changed)
 Q_PROPERTY(QString earlierNotice READ earlierNotice NOTIFY changed)
 Q_PROPERTY(bool unsavedNew READ unsavedNew NOTIFY changed)
 Q_PROPERTY(QString documentPath READ documentPath NOTIFY changed)
 Q_PROPERTY(QString currentRevision READ currentRevision NOTIFY changed)
 Q_PROPERTY(QString status READ status NOTIFY changed)
 Q_PROPERTY(bool automaticEnabled READ automaticEnabled NOTIFY changed)
 Q_PROPERTY(int automaticCount READ automaticCount NOTIFY changed)
 Q_PROPERTY(QString automaticNotice READ automaticNotice NOTIFY changed)
 Q_PROPERTY(QVariantMap catalog READ catalog NOTIFY changed)
 Q_PROPERTY(bool catalogVerified READ catalogVerified NOTIFY changed)
 Q_PROPERTY(QVariantList catalogStates READ catalogStates NOTIFY changed)
 Q_PROPERTY(QString catalogFile READ catalogFile NOTIFY changed)
 Q_PROPERTY(bool catalogProblem READ catalogProblem NOTIFY changed)
 Q_PROPERTY(QString catalogNotice READ catalogNotice NOTIFY changed)
 Q_PROPERTY(QVariantMap history READ history NOTIFY changed)
 Q_PROPERTY(QVariantMap comparison READ comparison NOTIFY changed)
 Q_PROPERTY(QUrl historyUrl READ historyUrl NOTIFY changed)
 Q_PROPERTY(QString historyFile READ historyFile NOTIFY changed)
 Q_PROPERTY(QString comparedFile READ comparedFile NOTIFY changed)
 Q_PROPERTY(bool historyProblem READ historyProblem NOTIFY changed)
 Q_PROPERTY(QString historyNotice READ historyNotice NOTIFY changed)
 Q_PROPERTY(QVariantMap signedChain READ signedChain NOTIFY changed)
 Q_PROPERTY(QString documentId READ documentId NOTIFY changed)
 Q_PROPERTY(bool identityProblem READ identityProblem NOTIFY changed)
 Q_PROPERTY(QString identityNotice READ identityNotice NOTIFY changed)
 Q_PROPERTY(QVariantMap transactionIntent READ transactionIntent NOTIFY changed)
 Q_PROPERTY(QVariantMap transactionInspection READ transactionInspection NOTIFY changed)
 Q_PROPERTY(bool transactionProblem READ transactionProblem NOTIFY changed)
 Q_PROPERTY(QString transactionNotice READ transactionNotice NOTIFY changed)
 Q_PROPERTY(QString recoveryNotice READ recoveryNotice NOTIFY changed)
public:
 explicit EditorController(QObject *parent=nullptr);
 ~EditorController() override;
 void start(const QString &engine,const QString &path);
 void startNew(const QString &engine);
 QString source()const{return initial;}
 QString newline()const{return lineEnding;}
 QVariantMap documentModel()const{return model;}
 QString error()const{return failure;}
 QString trust()const{return QStringLiteral("Validated local draft · static preview");}
 int selected()const{return 0;}
 bool ready()const{return false;} // static preview intentionally disables forms
 bool busy()const{return running;}
 // Checking a draft never blocks typing. A newer draft is checked again afterwards.
 bool locked()const{return running&&operation!="editor-preview"&&operation!="editor-earlier-list";}
 bool openedSource()const{return loaded;}
 bool valid()const{return loaded&&!running&&validated&&draft==verified;}
 bool dirty()const{return loaded&&draft!=saved;}
 bool saveable()const{return !fresh&&fileSaveable;}
 // Pressing Save while the text is still being checked saves it right after the check.
 bool canSave()const{return loaded&&dirty()&&failure.isEmpty()&&!locked()&&!saveWanted;}
 bool saveWaiting()const{return saveWanted;}
 double savedAt()const{return savedTime;} // In this window. 0: not yet.
 double fileModified()const{return fileTime;}
 QString saveProblem()const{return saveReason;}
 QVariantMap changedFile()const{return fileNow;}
 QVariantMap unfinished()const{return stoppedSave;}
 bool keepEarlier()const{return keeping;}
 void setKeepEarlier(bool keep);
 QVariantList earlier()const{return earlierTexts;}
 QString earlierFolder()const{return shelf;}
 QVariantMap earlierText()const{return earlierOne;}
 bool earlierProblem()const{return problem(earlierMessage);}
 QString earlierNotice()const{return earlierMessage;}
 bool unsavedNew()const{return fresh;} // Only in this window; there is no file yet.
 QString documentPath()const{return path;}
 QString currentRevision()const{return revision;}
 QString status()const{return message;}
 bool automaticEnabled()const{return autoTimer.isActive();}
 int automaticCount()const{return autoCount;}
 QString automaticNotice()const{return autoMessage;}
 QVariantMap catalog()const{return catalogInfo;}
 bool catalogVerified()const{return catalogMatches;}
 // The file names of what is open now. They are for showing, not for deciding.
 QVariantList catalogStates()const{return catalogEntryStates;}
 QString catalogFile()const{return catalogInfo.isEmpty()?QString():catalogPath;}
 bool catalogProblem()const{return problem(catalogMessage);}
 QUrl historyUrl()const{return historyInfo.isEmpty()?QUrl():QUrl::fromLocalFile(historyPath);}
 QString historyFile()const{return historyInfo.isEmpty()?QString():historyPath;}
 QString comparedFile()const{return historyComparison.isEmpty()?QString():comparePath;}
 bool historyProblem()const{return problem(historyMessage);}
 bool identityProblem()const{return problem(identityMessage);}
 bool transactionProblem()const{return problem(txnMessage);}
 QString catalogNotice()const{return catalogMessage;}
 QVariantMap history()const{return historyInfo;}
 QVariantMap comparison()const{return historyComparison;}
 QString historyNotice()const{return historyMessage;}
 QVariantMap signedChain()const{return historyChain;}
 QString documentId()const{return docId;}
 QString identityNotice()const{return identityMessage;}
 QVariantMap transactionIntent()const{return txnIntent;}
 QVariantMap transactionInspection()const{return txnInspection;}
 QString transactionNotice()const{return txnMessage;}
 QString recoveryNotice()const{return recoveryMessage;}
 Q_INVOKABLE void update(const QString &text);
 Q_INVOKABLE void save();
 // Only after the person was asked: replaces the text that was in the file at that moment.
 Q_INVOKABLE void saveOverOther();
 Q_INVOKABLE void compareWithFile();
 Q_INVOKABLE void clearChangedFile();
 Q_INVOKABLE void finishUnfinished(bool newer);
 Q_INVOKABLE void watchEarlier(bool on);
 Q_INVOKABLE void openEarlier(const QString &id);
 Q_INVOKABLE void closeEarlier();
 Q_INVOKABLE void bringBackEarlier();
 Q_INVOKABLE void copyEarlier(const QUrl &destination);
 Q_INVOKABLE void deleteEarlier();
 Q_INVOKABLE void saveAs(const QString &path);
 Q_INVOKABLE void saveUrl(const QUrl &url){if(url.isLocalFile()&&url.host().isEmpty()&&!url.hasQuery()&&!url.hasFragment())saveAs(url.toLocalFile());}
 Q_INVOKABLE void checkpointUrl(const QUrl &url);
 Q_INVOKABLE void restoreUrl(const QUrl &url);
 Q_INVOKABLE void checkpoint(const QString &destination);
 Q_INVOKABLE void restore(const QString &recovery);
 Q_INVOKABLE void checkpointEncrypted(const QString &destination,const QString &recipients);
 Q_INVOKABLE void restoreEncrypted(const QString &recovery,const QString &identity);
 Q_INVOKABLE void checkpointEncryptedUrl(const QUrl &destination,const QString &recipients);
 Q_INVOKABLE void restoreEncryptedUrl(const QUrl &recovery,const QUrl &identity);
 Q_INVOKABLE void enableAutomatic(const QUrl &directory,const QString &recipients,int seconds);
 Q_INVOKABLE void disableAutomatic();
 Q_INVOKABLE void inspectRevision(const QUrl &record);
 Q_INVOKABLE void inspectSignedRevision(const QUrl &record,const QUrl &signature,const QUrl &trustedKey);
 Q_INVOKABLE void verifySignedHistory(const QVariantList &records);
 Q_INVOKABLE void saveIdentityCopy(const QUrl &destination,const QString &change);
 Q_INVOKABLE void clearIdentity();
 Q_INVOKABLE void compareRevision(const QUrl &record);
 Q_INVOKABLE void restoreRevision(const QUrl &destination);
 Q_INVOKABLE void snapshotEncryptedRevision(const QUrl &destination,const QString &recipients);
 Q_INVOKABLE void inspectEncryptedRevision(const QUrl &record,const QUrl &identity);
 Q_INVOKABLE void compareEncryptedRevision(const QUrl &record,const QUrl &leftIdentity,const QUrl &rightIdentity);
 Q_INVOKABLE void exportEncryptedRevisionPlaintext(const QUrl &destination,const QUrl &identity);
 Q_INVOKABLE void clearHistory();
 Q_INVOKABLE void clearCatalog();
 Q_INVOKABLE void createCatalog(const QUrl &destination,const QVariantList &records);
 Q_INVOKABLE void inspectCatalog(const QUrl &record);
 Q_INVOKABLE void verifyCatalog();
 Q_INVOKABLE void createEncryptedCatalog(const QUrl &destination,const QVariantList &records,const QUrl &recordIdentity,const QString &recipient);
 Q_INVOKABLE void inspectEncryptedCatalog(const QUrl &record,const QUrl &catalogIdentity);
 Q_INVOKABLE void verifyEncryptedCatalog(const QUrl &catalogIdentity,const QUrl &recordIdentity);
 Q_INVOKABLE void readReceipt(const QUrl &receipt);
 Q_INVOKABLE void inspectReceiptFiles();
 Q_INVOKABLE void recoverReceiptCopy(const QUrl &destination,bool useBackup);
 Q_INVOKABLE void clearTransaction();
 Q_INVOKABLE void snapshotUrl(const QUrl &destination);
 Q_INVOKABLE void selectForm(int){}
 // A free name in the folder of the document, such as "Guide backup.gmd". Only a suggestion; the engine still refuses a taken name.
 Q_INVOKABLE QUrl beside(const QString &ending)const;
signals:
 void changed();
 void opened();
 void restored(const QString &text);
 // One earlier text for this window. The editor puts it in as one step that can be undone.
 void broughtBack(const QString &text);
 void savedNow();
private:
 static bool problem(const QString &notice);
 void launch(const QString &op,const QString &destination={},const QStringList &extra={});
 void finish(int code,QProcess::ExitStatus exit);
 void stop(const QString &why);
 void direct(const QString &op,const QStringList &args,const QByteArray &input={});
 void finishDirect(int code,QProcess::ExitStatus exit);
 void saveOver(const QString &over);
 void refuseSave(const QString &reason);
 void idle();
 QByteArray encoded(const QString &text)const;
 QByteArray baseAnd(const QString &text)const{return initial.toUtf8()+text.toUtf8();}
 QStringList baseArguments()const{return {revision,lineEnding,QString::number(initial.toUtf8().size())};}
 QString store,saveReason,saveTarget,shelf,earlierMessage;
 QStringList directArguments,nextArguments;
 QByteArray directInput,nextInput;
 QString nextOperation; // Asked while a check or the list was still running.
 QVariantMap fileNow,stoppedSave,earlierOne;
 QVariantList earlierTexts;
 double savedTime=0,fileTime=0;
 bool fileSaveable=false,saveWanted=false,keeping=true,watching=false;
 bool catalogRecords(const QString &output,const QVariantList &records,const QString &suffix,QStringList &paths,QStringList &names)const;
 QProcess process;
 QTimer deadline,debounce,autoTimer;
 void automaticTick();
 void stopAutomatic(const QString &message);
 QString autoDirectory,autoMessage;
 QStringList autoRecipients;
 QByteArray autoLastDigest;
 int autoCount=0;
 bool autoOperation=false;
 QString pendingCopyPath;
 QString engine,path,initial,draft,saved,verified,pending,revision,operation,failure,message,recoveryMessage,lineEnding;
 QByteArray response;
 QVariantMap model,historyInfo,historyComparison;
 QString historyPath,comparePath,historyMessage;
 bool discardHistoryResult=false;
 QVariantMap historyChain;
 int chainExpected=0;
 QString docId,identityMessage,identityChange;
 QVariantMap catalogInfo;
 QVariantList catalogEntryStates;
 QString catalogPath,catalogMessage;
 QStringList catalogExpectedNames;
 bool catalogMatches=false,discardCatalogResult=false;
 QVariantMap txnIntent,txnInspection;
 QString txnPath,txnMessage;
 bool discardTxnResult=false;
 bool fresh=false;
 bool loaded=false,running=false,validated=false,timedOut=false;
};
