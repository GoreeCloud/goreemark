import QtQuick
import QtQuick.Controls
// Shows the real state. Pressing asks for the other one; it moves only when that has happened.
AbstractButton{
 id:toggle
 required property var look
 property bool on:false
 implicitWidth:52;implicitHeight:44;opacity:enabled||on?1:.45
 Accessible.role:Accessible.CheckBox;Accessible.checkable:true;Accessible.checked:on;Accessible.name:text
 contentItem:Item{}
 background:Item{
  Rectangle{
   anchors.centerIn:parent;width:52;height:32;radius:16;color:toggle.on?toggle.look.accent:toggle.look.field
   Rectangle{x:toggle.on?24:4;y:4;width:24;height:24;radius:12;color:toggle.look.canvas}
   Rectangle{visible:toggle.visualFocus;anchors.fill:parent;anchors.margins:-3;radius:19;color:"transparent";border.width:2;border.color:toggle.look.accent}
  }
 }
 Keys.onReturnPressed:click()
}
