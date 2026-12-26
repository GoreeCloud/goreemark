import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
CheckBox{
 id:tick
 required property var look
 leftPadding:0;topPadding:6;bottomPadding:6;Layout.fillWidth:true
 indicator:Rectangle{
  x:0;y:7;width:22;height:22;radius:4;color:tick.checked?tick.look.accent:"transparent";border.width:tick.visualFocus?3:2;border.color:tick.checked||tick.visualFocus?tick.look.accent:tick.look.field
  Mark{visible:tick.checked;anchors.centerIn:parent;scale:.8;ink:tick.look.canvas}
 }
 contentItem:Words{look:tick.look;text:tick.text;leftPadding:34;Accessible.ignored:true}
}
