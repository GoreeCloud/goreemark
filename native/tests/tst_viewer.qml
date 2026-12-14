import QtQuick
import QtTest
import "../qml"
Item{
 width:760;height:1200
 DocumentView{id:view;anchors.fill:parent;controller:formController}
 TestCase{
  name:"NativeViewer";when:windowShown
  function waitReady(){tryVerify(()=>formController.ready&&!formController.busy,10000)}
  function test_navigation(){
   failOnWarning(/.*/);waitReady()
   compare(formController.documentModel.form_count,2)
   verify(formController.documentModel.blocks.length>=9)
   compare(formController.documentModel.blocks[0].text,"Family learning")
   compare(formController.selected,0)
   let button=findChild(view,"openForm_1")
   verify(button!==null)
   button.forceActiveFocus()
   keyClick(Qt.Key_Space)
   waitReady()
   compare(formController.outputs[0].value,"4")
   formController.setValue("x","5");waitReady()
   compare(formController.outputs[0].value,"10")
   formController.selectForm(2);waitReady()
   compare(formController.outputs[0].value,"false")
   formController.setValue("y","true");waitReady()
   formController.selectForm(1);waitReady()
   compare(formController.outputs[0].value,"10")
   let back=findChild(view,"backToDocument")
   back.forceActiveFocus();keyClick(Qt.Key_Space);waitReady()
   compare(formController.selected,0)
   tryVerify(()=>findChild(view,"openForm_1")!==null)
   let imageBlock=formController.documentModel.blocks.findIndex(b=>b.kind==="image")
   let im=findChild(view,"image_"+imageBlock)
   verify(im!==null)
   if(formController.documentModel.blocks[imageBlock].data)tryCompare(im,"status",Image.Ready,5000)
   let quizIndex=formController.documentModel.blocks.findIndex(b=>b.kind==="quiz")
   let reveal=findChild(view,"reveal_"+quizIndex)
   reveal.forceActiveFocus();keyClick(Qt.Key_Space)
   compare(reveal.checked,true)
   if(evidenceDirectory!=="")grabImage(view).save(evidenceDirectory+"/viewer-wide.png")
  }
 }
}
