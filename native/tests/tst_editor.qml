import QtQuick
import QtTest
import "../qml"
Item{
 width:1100;height:780
 id:view
 Component{id:editorWindow;EditorMain{controller:editorController}}
 TestCase{
  name:"NativeEditor";when:windowShown
  function waitValid(){tryVerify(()=>editorController.valid,10000)}
  function test_edit(){
   failOnWarning(/.*/);waitValid()
   let window=createTemporaryObject(editorWindow,view)
   verify(window!==null);wait(100)
   let source=findChild(window,"source")
   compare(source.text,editorController.source)
   source.insert(source.length,"\nx")
   waitValid()
   verify(source.text.endsWith("x"))
   let changed=source.text
   source.undo();waitValid();verify(source.text!==changed)
   source.redo();waitValid();compare(source.text,changed)
   source.insert(0,"invalid ")
   tryVerify(()=>!editorController.busy&&editorController.error.length>0,10000)
   verify(!editorController.valid)
   verify(editorController.dirty)
   let invalid=source.text
   editorController.checkpoint(recoveryPath)
   tryVerify(()=>!editorController.busy&&editorController.recoveryNotice.includes("Recovery copy saved"),10000)
   verify(editorController.dirty)
   source.undo();waitValid();compare(source.text,changed)
   editorController.restore(recoveryPath)
   tryCompare(source,"text",invalid,10000)
   tryVerify(()=>!editorController.busy&&editorController.error.length>0,10000)
   verify(!editorController.valid)
   editorController.restore(wrongRecoveryPath)
   tryVerify(()=>!editorController.busy&&editorController.error.includes("belongs to another document"),10000)
   compare(source.text,invalid)
   if(GMD_ENCRYPTED_RECOVERY!==""){
    editorController.checkpointEncrypted(GMD_ENCRYPTED_RECOVERY,"bad")
    verify(editorController.error.includes("public key is not valid"))
    let copyDialog=findChild(window,"encryptedCopyDialog")
    copyDialog.chosen="file://"+GMD_ENCRYPTED_RECOVERY
    copyDialog.open();tryVerify(()=>copyDialog.visible)
    findChild(copyDialog,"recoveryRecipients").text=GMD_RECIPIENT
    verify(findChild(copyDialog,"confirmEncryptedCopy").enabled)
    findChild(copyDialog,"confirmEncryptedCopy").clicked()
    tryVerify(()=>!editorController.busy&&editorController.recoveryNotice.includes("Locked recovery copy saved"),10000)
    verify(editorController.dirty)
    source.text=changed;waitValid()
    editorController.restoreEncrypted(GMD_ENCRYPTED_RECOVERY,GMD_WRONG_IDENTITY)
    tryVerify(()=>!editorController.busy&&editorController.error.includes("could not be brought back"),10000)
    compare(source.text,changed)
    verify(editorController.valid)
    editorController.restoreEncrypted(GMD_BAD_ENCRYPTED,GMD_IDENTITY)
    tryVerify(()=>!editorController.busy&&editorController.error.includes("could not be brought back"),10000)
    compare(source.text,changed)
    editorController.restoreEncrypted(GMD_WRONG_ENCRYPTED,GMD_IDENTITY)
    tryVerify(()=>!editorController.busy&&editorController.error.includes("belongs to another document"),10000)
    compare(source.text,changed)
    let restoreDialog=findChild(window,"encryptedRestoreDialog")
    restoreDialog.chosen="file://"+GMD_ENCRYPTED_RECOVERY
    restoreDialog.identity="file://"+GMD_IDENTITY
    restoreDialog.open();tryVerify(()=>restoreDialog.visible)
    verify(findChild(restoreDialog,"confirmEncryptedRestore").enabled)
    findChild(restoreDialog,"confirmEncryptedRestore").clicked()
    tryCompare(source,"text",invalid,10000)
    tryVerify(()=>!editorController.busy&&editorController.error.length>0,10000)
    verify(!editorController.valid)
   }
   source.text=changed;waitValid()
   if(snapshotPath!==""){
    let snapshot=findChild(window,"snapshotConfirm")
    snapshot.chosen="file://"+snapshotPath
    snapshot.open();tryVerify(()=>snapshot.visible)
    snapshot.accept()
    tryVerify(()=>!editorController.busy&&editorController.status.includes("Version saved"),10000)
    verify(editorController.dirty)
    verify(editorController.valid)
    compare(source.text,changed)
    editorController.snapshotUrl("file://"+snapshotPath)
    tryVerify(()=>!editorController.busy&&editorController.error.includes("Copy not confirmed"),10000)
    verify(editorController.dirty)
    verify(editorController.valid)
   }
   window.close();tryVerify(()=>findChild(window,"closePrompt").visible)
   verify(window.visible)
   findChild(window,"closePrompt").close()
   editorController.saveAs(copyPath)
   tryVerify(()=>!editorController.busy&&editorController.status.includes("Saved as a new file"),10000)
   verify(!editorController.dirty)
   compare(editorController.documentPath,copyPath)
   window.close();tryVerify(()=>!window.visible)
   editorController.saveAs(copyPath)
   tryVerify(()=>!editorController.busy&&editorController.error.length>0,10000)
   window.show();wait(100)
   source.insert(source.length," more");waitValid()
   verify(editorController.dirty)
   window.close();tryVerify(()=>findChild(window,"closePrompt").visible)
   findChild(window,"discardDraft").clicked()
   tryVerify(()=>!window.visible)
  }
 }
}
