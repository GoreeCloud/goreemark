import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
// A full-width row that leads somewhere.
Button{
 id:row
 required property var look
 property string note
 property bool last:false
 Layout.fillWidth:true;leftPadding:0;rightPadding:0;topPadding:8;bottomPadding:8;implicitHeight:Math.max(look.tall(48),inside.implicitHeight+16);opacity:enabled?1:.45
 Accessible.name:text;Accessible.description:note
 contentItem:RowLayout{
  id:inside;spacing:12
  ColumnLayout{
   spacing:0;Layout.fillWidth:true
   Words{look:row.look;text:row.text;Accessible.ignored:true}
   Words{visible:row.note!=="";look:row.look;soft:true;size:13;text:row.note;Accessible.ignored:true}
  }
  Mark{zoom:row.look.zoom;ink:row.look.accent;kind:"next"}
 }
 background:Rectangle{
  color:row.down||row.hovered?row.look.bar:"transparent";radius:row.visualFocus?4:0;border.width:row.visualFocus?2:0;border.color:row.look.accent
  Rectangle{visible:!row.last;anchors{left:parent.left;right:parent.right;bottom:parent.bottom}height:1;color:row.look.line}
 }
 Keys.onReturnPressed:click()
 Keys.onEnterPressed:click()
}
