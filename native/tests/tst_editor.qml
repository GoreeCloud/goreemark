import QtQuick
import QtTest
import "../qml"
Item{
 width:1100;height:780
 EditorView{id:view;anchors.fill:parent;controller:editorController}
 TestCase{
  name:"NativeEditor";when:windowShown
  function waitValid(){tryVerify(()=>editorController.valid,10000)}
  function test_edit(){
   failOnWarning(/.*/);waitValid()
   let source=findChild(view,"source")
   compare(source.text,editorController.source)
   source.forceActiveFocus()
   keyClick(Qt.Key_End,Qt.ControlModifier)
   keyClick(Qt.Key_Return)
   keyClick(Qt.Key_X)
   waitValid()
   verify(source.text.endsWith("x"))
   let changed=source.text
   source.undo();waitValid();verify(source.text!==changed)
   source.redo();waitValid();compare(source.text,changed)
   source.insert(0,"invalid ")
   tryVerify(()=>!editorController.busy&&editorController.error.length>0,10000)
   verify(!editorController.valid)
   source.undo();waitValid();compare(source.text,changed)
   editorController.saveAs(copyPath)
   tryVerify(()=>!editorController.busy&&editorController.status.includes("saved"),10000)
   editorController.saveAs(copyPath)
   tryVerify(()=>!editorController.busy&&editorController.error.length>0,10000)
  }
 }
}
