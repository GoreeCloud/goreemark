import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
RadioButton{
 id:pick
 required property var look
 property string note
 leftPadding:0;topPadding:8;bottomPadding:8;Layout.fillWidth:true;opacity:enabled?1:.45
 indicator:Rectangle{
  x:0;y:8+2*pick.look.zoom;width:20*pick.look.zoom;height:width;radius:width/2;color:"transparent";border.width:pick.visualFocus?3:2;border.color:pick.checked||pick.visualFocus?pick.look.accent:pick.look.field
  Rectangle{visible:pick.checked;anchors.centerIn:parent;width:10*pick.look.zoom;height:width;radius:width/2;color:pick.look.accent}
 }
 contentItem:ColumnLayout{
  spacing:0
  Words{look:pick.look;text:pick.text;leftPadding:32*pick.look.zoom;Accessible.ignored:true}
  Words{visible:pick.note!=="";look:pick.look;soft:true;size:13;text:pick.note;leftPadding:32*pick.look.zoom;Accessible.ignored:true}
 }
 Accessible.name:text;Accessible.description:note
}
