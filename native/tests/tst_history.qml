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
   findChild(window,"revisionHistory").clicked()
   let dialog=findChild(window,"historyDialog")
   tryVerify(()=>dialog.visible)
   editorController.inspectRevision("file://"+GMD_HISTORY_LEFT)
   tryVerify(()=>!editorController.busy&&!!editorController.history.revision,10000)
   let revision=editorController.history.revision
   verify(findChild(dialog,"historyDetails").text.includes(revision))
   compare(editorController.history.newline,"CRLF")
   editorController.compareRevision("file://"+GMD_HISTORY_RIGHT)
   tryVerify(()=>!editorController.busy&&!!editorController.comparison.right_revision,10000)
   verify(!editorController.comparison.identical)
   compare(editorController.comparison.left_changed_lines,1)
   compare(editorController.comparison.right_changed_lines,1)
   verify(findChild(dialog,"historyComparison").text.includes("Changed line span"))
   verify(findChild(dialog,"restoreHistory").enabled)
   editorController.restoreRevision("file://"+GMD_HISTORY_RESTORE)
   tryVerify(()=>!editorController.busy&&editorController.historyNotice.includes("restored to new copy"),10000)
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
