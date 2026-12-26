import QtQuick
import QtTest
import "../qml"
Item{
 id:view;width:1100;height:800
 Component{id:editorWindow;EditorMain{controller:editorController}}
 TestCase{
  name:"NativeTransactionRecovery";when:windowShown
  function test_transaction(){
   failOnWarning(/.*/)
   tryVerify(()=>editorController.valid,10000)
   let window=createTemporaryObject(editorWindow,view)
   verify(window!==null)
   let source=findChild(window,"source")
   source.insert(source.length,"\nunsaved independent text")
   tryVerify(()=>editorController.valid,10000)
   let draft=source.text
   findChild(window,"transactionRecovery").clicked()
   let dialog=findChild(window,"transactionDialog")
   tryVerify(()=>dialog.visible)
   let inspect=findChild(dialog,"inspectTransaction")
   let recover=findChild(dialog,"recoverCopy")
   verify(!inspect.enabled&&!recover.enabled&&!dialog.fromSource&&!dialog.fromBackup)
   editorController.readReceipt("https://example.invalid/intent.gmdtxn")
   verify(!inspect.enabled)
   editorController.readReceipt("file://"+GMD_TXN_BAD)
   tryVerify(()=>!editorController.busy&&editorController.transactionNotice.includes("not confirmed"),10000)
   verify(!inspect.enabled)
   editorController.readReceipt("file://"+GMD_TXN_RECEIPT)
   tryVerify(()=>!editorController.busy&&inspect.enabled,10000)
   verify(findChild(dialog,"transactionDetails").text.includes("Candidate SHA-256:"))
   verify(!recover.enabled&&!dialog.fromBackup)
   inspect.clicked()
   tryVerify(()=>!editorController.busy&&recover.enabled&&dialog.fromBackup,10000)
   verify(!dialog.fromSource);compare(dialog.result[0],"The save was finished")
   compare(editorController.transactionInspection.source.state,"candidate")
   compare(editorController.transactionInspection.backup.state,"original")
   compare(editorController.transactionInspection.stage.state,"candidate")
   verify(findChild(dialog,"transactionStates").text.includes("Stage: candidate"))
   let confirm=findChild(window,"transactionConfirm")
   confirm.useBackup=true;confirm.chosen="file://"+GMD_TXN_COPY
   confirm.open();tryVerify(()=>confirm.visible)
   confirm.reject()
   verify(recover.enabled&&dialog.fromBackup)
   confirm.useBackup=true;confirm.chosen="file://"+GMD_TXN_COPY
   confirm.open();tryVerify(()=>confirm.visible)
   confirm.accept()
   tryVerify(()=>!editorController.busy&&editorController.transactionNotice.includes("New text saved"),10000)
   verify(!recover.enabled&&!dialog.fromBackup)
   compare(source.text,draft);verify(editorController.dirty);verify(editorController.valid)
   compare(editorController.status,"Your text is unchanged.")
   inspect.clicked()
   tryVerify(()=>!editorController.busy&&recover.enabled&&dialog.fromBackup,10000)
   editorController.recoverReceiptCopy("file://"+GMD_TXN_COPY,true)
   tryVerify(()=>!editorController.busy&&editorController.transactionNotice.includes("not confirmed"),10000)
   verify(!inspect.enabled&&!recover.enabled&&!dialog.fromBackup)
   editorController.readReceipt("file://"+GMD_TXN_POST)
   tryVerify(()=>!editorController.busy&&inspect.enabled,10000)
   inspect.clicked()
   tryVerify(()=>!editorController.busy&&editorController.transactionInspection.stage.state==="missing",10000)
   verify(!recover.enabled&&!dialog.fromSource&&!dialog.fromBackup)
   dialog.close();tryVerify(()=>!dialog.visible)
   verify(!editorController.transactionIntent.record_sha256)
   verify(!editorController.transactionInspection.pattern)
   compare(source.text,draft);verify(editorController.dirty);verify(editorController.valid)
  }
 }
}
