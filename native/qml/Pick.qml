import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
RadioButton{
 id:pick
 required property var look
 property string note
 leftPadding:0;topPadding:8;bottomPadding:8;Layout.fillWidth:true;opacity:enabled?1:.45
 indicator:Rectangle{
  x:0;y:10;width:20;height:20;radius:10;color:"transparent";border.width:pick.visualFocus?3:2;border.color:pick.checked||pick.visualFocus?pick.look.accent:pick.look.field
  Rectangle{visible:pick.checked;anchors.centerIn:parent;width:10;height:10;radius:5;color:pick.look.accent}
 }
 contentItem:ColumnLayout{
  spacing:0
  Words{look:pick.look;text:pick.text;leftPadding:32;Accessible.ignored:true}
  Words{visible:pick.note!=="";look:pick.look;soft:true;size:13;text:pick.note;leftPadding:32;Accessible.ignored:true}
 }
 Accessible.name:text;Accessible.description:note
}
