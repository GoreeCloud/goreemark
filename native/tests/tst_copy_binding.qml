import QtQuick
import QtTest
import "../qml"
Item{
 id:view;width:1100;height:800
 Component{id:editorWindow;EditorMain{controller:editorController}}
 TestCase{
  name:"NativeCopyBinding";when:windowShown
  function test_copy_binding(){
   failOnWarning(/.*/)
   tryVerify(()=>editorController.valid,10000)
   let window=createTemporaryObject(editorWindow,view)
   verify(window!==null)
   let source=findChild(window,"source")
   let original=editorController.documentPath
   let originalRevision=editorController.currentRevision
   source.insert(source.length,"\nCopy edit\n")
   tryVerify(()=>editorController.valid,10000)
   let draft=source.text
   editorController.saveAs(copyPath)
   tryVerify(()=>!editorController.busy,10000)
   if(GMD_COPY_FAILURE!==""){
    // The text stays ready for another name, and it is not called saved.
    verify(editorController.valid);verify(editorController.dirty);verify(editorController.error!=="")
    compare(editorController.documentPath,original)
    compare(editorController.currentRevision,originalRevision)
    compare(source.text,draft)
    return
   }
   verify(editorController.valid);verify(!editorController.dirty)
   compare(editorController.documentPath,copyPath)
   verify(editorController.documentPath!==original)
   verify(editorController.currentRevision!==originalRevision)
   compare(source.text,draft)
   compare(editorController.source,draft)
   let copyRevision=editorController.currentRevision
   source.insert(source.length,"Second edit\n")
   tryVerify(()=>editorController.valid,10000)
   // From here Save updates the copy and never the original.
   editorController.save();tryVerify(()=>!editorController.busy&&!editorController.dirty,10000)
   verify(editorController.valid);verify(!editorController.dirty)
   compare(editorController.documentPath,copyPath)
   verify(editorController.currentRevision!==copyRevision)
   compare(editorController.saveProblem,"")
  }
 }
}
