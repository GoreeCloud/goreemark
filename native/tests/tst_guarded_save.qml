import QtQuick
import QtTest
import "../qml"
Item{
 id:view;width:1100;height:800
 Component{id:editorWindow;EditorMain{controller:editorController}}
 TestCase{
  name:"NativeGuardedSave";when:windowShown
  function test_guarded_save(){
   failOnWarning(/.*/)
   tryVerify(()=>editorController.valid,10000)
   let window=createTemporaryObject(editorWindow,view)
   verify(window!==null)
   let source=findChild(window,"source")
   let action=findChild(window,"guardedSave")
   verify(!action.enabled)
   let originalRevision=editorController.currentRevision
   source.insert(source.length,"\nFirst edit\n")
   tryVerify(()=>editorController.valid&&action.enabled,10000)
   let draft=source.text
   action.trigger()
   let dialog=findChild(window,"guardedSaveDialog")
   tryVerify(()=>dialog.visible)
   let button=findChild(dialog,"confirmGuardedSave")
   let consent=findChild(dialog,"replaceConsent")
   // A free name beside the document is suggested; an existing file never is.
   verify(/backup( [0-9]+)?\.gmd$/.test(decodeURIComponent(dialog.backup))&&dialog.receipt.toString().endsWith(".gmdtxn"));dialog.backup="file://"+GMD_SAVE_BACKUP
   dialog.receipt="file://"+GMD_SAVE_RECEIPT
   verify(!button.enabled)
   consent.checked=true;verify(button.enabled)
   dialog.reject()
   tryVerify(()=>!dialog.visible)
   compare(editorController.currentRevision,originalRevision)
   verify(editorController.dirty)
   editorController.replaceLocalConfirmed("file://"+GMD_SAVE_BACKUP,"file://"+GMD_SAVE_RECEIPT,false)
   verify(!editorController.busy)
   action.trigger();tryVerify(()=>dialog.visible)
   verify(!consent.checked)
   // A free name beside the document is suggested; an existing file never is.
   verify(/backup( [0-9]+)?\.gmd$/.test(decodeURIComponent(dialog.backup))&&dialog.receipt.toString().endsWith(".gmdtxn"));dialog.backup="file://"+GMD_SAVE_BACKUP
   dialog.receipt="file://"+GMD_SAVE_RECEIPT
   consent.checked=true;button.clicked()
   tryVerify(()=>!editorController.busy,10000)
   compare(source.text,draft)
   if(GMD_SAVE_LOST_REPLY==="1"){
    verify(editorController.replacementUncertain)
    compare(editorController.currentRevision,originalRevision)
    verify(editorController.dirty);verify(!editorController.valid)
    verify(!action.enabled)
    editorController.replaceLocalConfirmed("file://"+GMD_SAVE_BACKUP2,"file://"+GMD_SAVE_RECEIPT2,true)
    verify(!editorController.busy)
    editorController.checkpoint(recoveryPath)
    tryVerify(()=>!editorController.busy&&editorController.recoveryNotice.includes("Recovery copy saved"),10000)
    verify(editorController.replacementUncertain);verify(editorController.dirty);verify(!editorController.valid)
    return
   }
   verify(editorController.valid);verify(!editorController.dirty)
   verify(editorController.currentRevision!==originalRevision)
   let firstRevision=editorController.currentRevision
   source.insert(source.length,"Second edit\n")
   tryVerify(()=>editorController.valid&&action.enabled,10000)
   action.trigger();tryVerify(()=>dialog.visible)
   dialog.backup="file://"+GMD_SAVE_BACKUP2
   dialog.receipt="file://"+GMD_SAVE_RECEIPT2
   consent.checked=true;button.clicked()
   tryVerify(()=>!editorController.busy,10000)
   verify(editorController.valid);verify(!editorController.dirty)
   verify(editorController.currentRevision!==firstRevision)
   let secondRevision=editorController.currentRevision
   source.insert(source.length,"Third unsaved edit\n")
   tryVerify(()=>editorController.valid,10000)
   draft=source.text
   editorController.replaceLocalConfirmed("file://"+GMD_SAVE_BACKUP2,"file://"+GMD_SAVE_RECEIPT2,true)
   tryVerify(()=>!editorController.busy&&editorController.replacementUncertain,10000)
   compare(source.text,draft)
   compare(editorController.currentRevision,secondRevision)
   verify(editorController.dirty);verify(!editorController.valid)
   verify(!action.enabled)
   verify(!findChild(window,"save").enabled)
   editorController.replaceLocalConfirmed("file://"+GMD_SAVE_BACKUP,"file://"+GMD_SAVE_RECEIPT,true)
   verify(!editorController.busy)
  }
 }
}
