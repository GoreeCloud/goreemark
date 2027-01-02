import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
// Exact values for someone who needs them, closed until asked for.
ColumnLayout{
 id:technical
 required property var look
 property alias checked:button.checked
 default property alias parts:inside.data
 spacing:0;Layout.fillWidth:true
 Button{
  id:button;checkable:true;Layout.fillWidth:true;implicitHeight:technical.look.tall(48);leftPadding:0;rightPadding:0
  text:"Technical details";Accessible.name:text;Accessible.description:checked?"Shown":"Hidden"
  contentItem:RowLayout{Words{look:technical.look;soft:true;text:button.text;Accessible.ignored:true}Mark{zoom:technical.look.zoom;ink:technical.look.soft;kind:"next";rotation:button.checked?90:0}}
  background:Rectangle{color:button.down||button.hovered?technical.look.bar:"transparent";border.width:button.visualFocus?2:0;border.color:technical.look.accent;radius:4}
  Keys.onReturnPressed:click()
 }
 ColumnLayout{id:inside;visible:button.checked;spacing:0;Layout.fillWidth:true}
}
