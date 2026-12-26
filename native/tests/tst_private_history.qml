import QtQuick
import QtTest
import "../qml"
Item{
 id:view;width:1100;height:780
 Component{id:editorWindow;EditorMain{controller:editorController}}
 TestCase{
  name:"NativeConfidentialHistory";when:windowShown
  function test_confidential_history(){
   failOnWarning(/.*/)
   tryVerify(()=>editorController.valid,10000)
   let window=createTemporaryObject(editorWindow,view)
   verify(window!==null)
   let source=findChild(window,"source")
   source.insert(source.length,"\nunsaved text")
   tryVerify(()=>editorController.valid,10000)
   let draft=source.text
   let snapshot=findChild(window,"encryptedSnapshot")
   snapshot.chosen="file://"+GMD_PRIVATE_SNAPSHOT
   snapshot.open();tryVerify(()=>snapshot.visible)
   findChild(snapshot,"revisionRecipients").text=GMD_RECIPIENT
   findChild(snapshot,"confirmEncryptedSnapshot").clicked()
   tryVerify(()=>!editorController.busy&&editorController.status.includes("Locked version saved"),10000)
   verify(editorController.dirty);verify(editorController.valid)
   findChild(window,"revisionHistory").trigger()
   // The buttons are off until the list of earlier texts is there.
   tryVerify(()=>!editorController.busy,10000)
   let dialog=findChild(window,"historyDialog")
   tryVerify(()=>dialog.visible)
   let action=findChild(window,"protectedAction")
   action.mode="inspect";action.record="file://"+GMD_PRIVATE_LEFT
   action.open();tryVerify(()=>action.visible)
   verify(!findChild(action,"confirmProtectedAction").enabled)
   action.leftIdentity="file://"+GMD_IDENTITY
   findChild(action,"confirmProtectedAction").clicked()
   tryVerify(()=>!editorController.busy&&!!editorController.history.encrypted,10000)
   compare(editorController.history.newline,"CRLF")
   verify(GMD_DOCUMENT_ID.length===36&&findChild(dialog,"historyDetails").text.includes("Document ID: "+GMD_DOCUMENT_ID))
   verify(!findChild(dialog,"restoreHistory").enabled)
   action.mode="compare";action.record="file://"+GMD_PRIVATE_RIGHT
   action.leftIdentity="file://"+GMD_IDENTITY
   action.open();tryVerify(()=>action.visible)
   verify(!findChild(action,"confirmProtectedAction").enabled)
   action.rightIdentity="file://"+GMD_OTHER_IDENTITY
   findChild(action,"confirmProtectedAction").clicked()
   tryVerify(()=>!editorController.busy&&!!editorController.comparison.encrypted,10000)
   compare(editorController.comparison.rows.length,2)
   verify(findChild(dialog,"historyComparison").text.includes("Same document ID"))
   compare(editorController.comparison.rows[0].text,"# Original")
   compare(editorController.comparison.rows[1].text,"# Updated")
   let rows=findChild(dialog,"diffRows")
   tryVerify(()=>rows.count===2&&rows.itemAt(0)!==null,5000)
   verify(findChild(rows.itemAt(0),"diffText").text.includes("# Original"))
   action.mode="export";action.record="file://"+GMD_PRIVATE_EXPORT
   action.open();tryVerify(()=>action.visible)
   verify(action.title.includes("unlocked"))
   action.leftIdentity="file://"+GMD_IDENTITY
   findChild(action,"confirmProtectedAction").clicked()
   tryVerify(()=>!editorController.busy&&editorController.historyNotice.includes("anyone can read"),10000)
   compare(source.text,draft);verify(editorController.dirty);verify(editorController.valid)
   editorController.exportEncryptedRevisionPlaintext("file://"+GMD_PRIVATE_EXPORT,"file://"+GMD_IDENTITY)
   tryVerify(()=>!editorController.busy&&editorController.historyNotice.includes("not confirmed"),10000)
   verify(!editorController.history.revision)
   editorController.inspectEncryptedRevision("file://"+GMD_PRIVATE_LEFT,"file://"+GMD_OTHER_IDENTITY)
   tryVerify(()=>!editorController.busy&&editorController.historyNotice.includes("not confirmed"),10000)
   verify(!editorController.history.revision)
   editorController.inspectEncryptedRevision("file://"+GMD_PRIVATE_LEFT,"file://"+GMD_IDENTITY)
   tryVerify(()=>!editorController.busy&&!!editorController.history.encrypted,10000)
   dialog.close();tryVerify(()=>!dialog.visible)
   verify(!editorController.history.revision);verify(!editorController.comparison.rows)
   compare(source.text,draft);verify(editorController.valid)
  }
 }
}
