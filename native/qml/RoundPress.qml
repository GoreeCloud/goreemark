import QtQuick
import QtQuick.Controls
Button{
 id:press
 required property var look
 required property string kind
 required property string says
 implicitWidth:44;implicitHeight:44;opacity:enabled?1:.45;Accessible.name:says
 contentItem:Item{Mark{anchors.centerIn:parent;ink:press.look.ink;kind:press.kind}}
 background:Rectangle{radius:22;color:press.down||press.hovered?press.look.tint:"transparent";border.width:press.visualFocus?2:0;border.color:press.look.accent}
 Keys.onReturnPressed:click()
 Keys.onEnterPressed:click()
}
