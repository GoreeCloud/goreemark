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
   let styled=findChild(view,"text_1")
   verify(styled!==null)
   verify(styled.styled)
   verify(styled.text.includes("<b>bold</b>"))
   verify(styled.text.includes("<i>italic</i>"))
   verify(styled.text.includes("<s>strike</s>"))
   verify(styled.text.includes("<tt>code</tt>"))
   verify(styled.text.includes("&lt;img src=x&gt;"))
   verify(!styled.text.includes("<img"))
   let blocks=formController.documentModel.blocks
   compare(blocks[2].kind,"table")
   compare(blocks[2].headers.join("|"),"Topic|Status|Pages")
   compare(blocks[2].rows[0].join("|"),"Reading|Started|12")
   let grid=findChild(view,"table_2")
   verify(grid!==null)
   verify(grid.wide)
   compare(grid.columns,3)
   compare(findChild(view,"cell_2_0").text,"Topic")
   verify(findChild(view,"cell_2_1").text.includes("<b>Status</b>"))
   verify(findChild(view,"cell_2_3").text.includes("<tt>Reading</tt>"))
   compare(findChild(view,"cell_2_3").Accessible.name,"Topic: Reading")
   compare(findChild(view,"cell_2_5").horizontalAlignment,Text.AlignRight)
   verify(findChild(view,"cell_2_6")!==null)
   // The declared table block uses the same view.
   compare(blocks[3].title,"Study")
   compare(findChild(view,"cell_3_2").text,"Science")
   if(evidenceDirectory!=="")grabImage(view).save(evidenceDirectory+"/viewer-table-wide.png")
   // A narrow window labels each value instead of squeezing the columns.
   parent.width=300
   tryCompare(grid,"wide",false)
   compare(grid.columns,1)
   tryVerify(()=>findChild(view,"cell_2_2")!==null)
   compare(findChild(view,"cell_2_2").text,"Pages: 12")
   verify(findChild(view,"cell_2_0").text.includes("Topic: <tt>Reading</tt>"))
   compare(findChild(view,"cell_2_2").Accessible.name,"Pages: 12")
   if(evidenceDirectory!=="")grabImage(view).save(evidenceDirectory+"/viewer-table-narrow.png")
   parent.width=760
   tryCompare(grid,"wide",true)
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
