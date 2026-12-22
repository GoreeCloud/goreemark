import QtQuick
import QtTest
import "../qml"
Item {
 id: fixture
 width: 760; height: 1000
 FormView { id: view; anchors.fill: parent; controller: formController }
 TestCase {
  name: "NativeForm"; when: windowShown
  function waitReady(){tryVerify(()=>formController.ready&&!formController.busy,10000)}
  function init(){failOnWarning(/.*/);fixture.width=760;waitReady();formController.reset();waitReady()}
  function test_controls(){
   let integer=findChild(view,"input_unit_cents")
   let choice=findChild(view,"input_plan")
   let quantity=findChild(view,"input_quantity")
   let discount=findChild(view,"input_discount")
   let note=findChild(view,"input_note")
   verify(quantity!==null);verify(discount!==null);verify(note!==null)
   compare(formController.outputs[0].value,"10000")
   verify(integer!==null);verify(choice!==null)
   integer.forceActiveFocus()
   keyClick(Qt.Key_Up)
   waitReady()
   compare(formController.values.unit_cents.value,"2501")
   formController.reset();waitReady()
   choice.forceActiveFocus()
   keyClick(Qt.Key_Down)
   waitReady()
   compare(formController.outputs[2].value,"Plus plan")
   quantity.forceActiveFocus()
   keyClick(Qt.Key_Right)
   waitReady()
   compare(formController.outputs[0].value,"12500")
   mouseClick(discount)
   waitReady()
   compare(formController.outputs[0].value,"12000")
   note.forceActiveFocus()
   keyClick(Qt.Key_A,Qt.ControlModifier)
   keyClick(Qt.Key_X)
   keyClick(Qt.Key_Return)
   waitReady()
   compare(formController.outputs[3].value,"x")
   let reset=findChild(view,"reset")
   reset.forceActiveFocus()
   keyClick(Qt.Key_Space)
   waitReady()
   compare(formController.outputs[0].value,"10000")
   compare(formController.outputs[3].value,"Example")
  }
  function test_narrow_and_accessible_names(){
   fixture.width=320
   wait(100)
   for (let pair of [["unit_cents","Unit price in cents"],["quantity","Quantity"],["discount","Apply discount"],["plan","Plan"],["note","Note"]]){
    let control=findChild(view,"input_"+pair[0])
    verify(control!==null)
    compare(control.Accessible.name,pair[1])
    verify(control.width<=320)
   }
   if(evidenceDirectory!=="")grabImage(view).save(evidenceDirectory+"/native-compact.png")
   fixture.width=760
   wait(100)
   if(evidenceDirectory!=="")grabImage(view).save(evidenceDirectory+"/native-wide.png")
  }
  function test_rollback(){
   formController.setValue("quantity","0");waitReady()
   verify(formController.error.length>0)
   compare(formController.outputs[0].value,"10000")
   compare(findChild(view,"input_quantity").value,4)
  }
 }
}
