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
  function luminance(c){
   const f=v=>v<=.03928?v/12.92:Math.pow((v+.055)/1.055,2.4)
   return .2126*f(c.r)+.7152*f(c.g)+.0722*f(c.b)
  }
  function contrast(a,b){
   const x=luminance(a),y=luminance(b)
   return (Math.max(x,y)+.05)/(Math.min(x,y)+.05)
  }
  function test_asides_and_colors_data(){return [{tag:"light",dark:false},{tag:"dark",dark:true}]}
  function test_asides_and_colors(data){
   failOnWarning(/.*/);waitReady()
   if(formController.selected>0){formController.selectForm(0);waitReady()}
   view.dark=data.dark
   verify((luminance(view.canvas)<.1)===data.dark)
   const blocks=formController.documentModel.blocks
   const expected={note:"Note",tip:"Tip",warning:"Warning",details:"Details"}
   for(const kind in expected){
    const i=blocks.findIndex(b=>b.kind===kind)
    verify(i>=0,kind)
    // The meaning is written, not only colored.
    tryVerify(()=>findChild(view,"asideLabel_"+i)!==null)
    const label=findChild(view,"asideLabel_"+i),body=findChild(view,"text_"+i)
    compare(label.text,expected[kind])
    verify(body.Accessible.name.startsWith(expected[kind]+": "))
    verify(!body.text.endsWith("\n")&&!body.text.endsWith("<br/>"))
    verify(contrast(label.color,view.canvas)>=4.5,kind)
    verify(contrast(body.color,view.canvas)>=7,kind)
   }
   const note=findChild(view,"text_"+blocks.findIndex(b=>b.kind==="note"))
   compare(note.text,"The library opens at nine.") // Text inside a note is plain in this profile.
   const code=findChild(view,"text_"+blocks.findIndex(b=>b.kind==="code"))
   compare(code.text,"val answer = 42")
   verify(contrast(code.color,view.tint)>=7)
   const cell=findChild(view,"cell_2_0")
   verify(contrast(cell.color,view.headerTint)>=7)
   verify(contrast(findChild(view,"trust").color,view.canvas)>=4.5)
   if(evidenceDirectory!=="")grabImage(view).save(evidenceDirectory+"/viewer-"+data.tag+".png")
   // A form opened from the document uses the same colors.
   formController.selectForm(1);waitReady()
   tryVerify(()=>findChild(view,"reset")!==null)
   verify(contrast(findChild(view,"result_0").color,view.canvas)>=4.5)
   if(evidenceDirectory!=="")grabImage(view).save(evidenceDirectory+"/form-"+data.tag+".png")
   formController.selectForm(0);waitReady()
  }
 }
}
