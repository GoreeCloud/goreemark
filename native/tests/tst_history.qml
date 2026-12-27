import QtQuick
import QtTest
import "../qml"
Item{
 id:view;width:1100;height:780
 Component{id:editorWindow;EditorMain{controller:editorController}}
 TestCase{
  name:"NativeRevisionHistory";when:windowShown
  function test_history(){
   failOnWarning(/.*/)
   tryVerify(()=>editorController.valid,10000)
   let window=createTemporaryObject(editorWindow,view)
   verify(window!==null)
   let source=findChild(window,"source")
   source.insert(source.length,"\nunsaved text")
   tryVerify(()=>editorController.valid,10000)
   let draft=source.text
   findChild(window,"revisionHistory").trigger()
   // The buttons are off until the list of earlier texts is there.
   tryVerify(()=>!editorController.busy,10000)
   let dialog=findChild(window,"historyDialog")
   tryVerify(()=>dialog.visible)
   editorController.inspectRevision("file://"+GMD_HISTORY_LEFT)
   tryVerify(()=>!editorController.busy&&!!editorController.history.revision,10000)
   let revision=editorController.history.revision
   verify(findChild(dialog,"historyDetails").text.includes(revision))
   compare(editorController.history.newline,"CRLF")
   verify(findChild(dialog,"historyDetails").text.includes("Document ID: none"))
   editorController.compareRevision("file://"+GMD_HISTORY_RIGHT)
   tryVerify(()=>!editorController.busy&&!!editorController.comparison.right_revision,10000)
   verify(!editorController.comparison.identical)
   compare(editorController.comparison.left_changed_lines,1)
   compare(editorController.comparison.right_changed_lines,1)
   verify(findChild(dialog,"historyComparison").text.includes("Changed line span"))
   verify(findChild(dialog,"historyComparison").text.includes("Document match unknown"))
   compare(editorController.comparison.detail,"complete")
   compare(editorController.comparison.rows.length,2)
   compare(editorController.comparison.rows[0].kind,"removed")
   compare(editorController.comparison.rows[0].text,"# Original")
   compare(editorController.comparison.rows[0].ending,"CRLF")
   compare(editorController.comparison.rows[1].kind,"added")
   compare(editorController.comparison.rows[1].text,"# Updated")
   let rows=findChild(dialog,"diffRows")
   verify(rows!==null)
   tryVerify(()=>rows.count===2&&rows.itemAt(0)!==null,5000)
   verify(findChild(rows.itemAt(0),"diffText").text.includes("# Original"))
   editorController.compareRevision("file://"+GMD_HISTORY_LEFT)
   tryVerify(()=>!editorController.busy&&editorController.comparison.identical,10000)
   compare(editorController.comparison.rows.length,0)
   if(GMD_HISTORY_BIG!==""){
    editorController.compareRevision("file://"+GMD_HISTORY_BIG)
    tryVerify(()=>!editorController.busy&&editorController.comparison.detail==="summary-only",10000)
    compare(editorController.comparison.rows.length,0)
    tryCompare(rows,"count",0)
   }
   verify(findChild(dialog,"restoreHistory").enabled)
   editorController.restoreRevision("file://"+GMD_HISTORY_RESTORE)
   tryVerify(()=>!editorController.busy&&editorController.historyNotice.includes("Brought back as a new file"),10000)
   compare(source.text,draft)
   verify(editorController.dirty)
   verify(editorController.valid)
   editorController.restoreRevision("file://"+GMD_HISTORY_RESTORE)
   tryVerify(()=>!editorController.busy&&editorController.historyNotice.includes("not confirmed"),10000)
   verify(!editorController.history.revision)
   verify(!findChild(dialog,"restoreHistory").enabled)
   editorController.inspectRevision("file://"+GMD_HISTORY_BAD)
   tryVerify(()=>!editorController.busy&&editorController.historyNotice.includes("not confirmed"),10000)
   verify(!editorController.history.revision)
   editorController.inspectRevision("https://example.invalid/revision.gmdrev")
   verify(!editorController.history.revision)
   compare(source.text,draft)
   verify(editorController.valid)
  }
 }
}
