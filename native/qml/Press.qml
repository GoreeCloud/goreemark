import QtQuick
import QtQuick.Controls
Button{
 id:press
 required property var look
 property bool quiet:false
 property color ground:"transparent"
 leftPadding:16;rightPadding:16;font.pixelSize:look.px(15);
 // Long words on a narrow page go on in the next line.
 implicitWidth:Math.min(look.room,leftPadding+rightPadding+implicitContentWidth);implicitHeight:Math.max(look.tall(44),contentItem.implicitHeight+20);opacity:enabled||!quiet?1:.45
 contentItem:Label{text:press.text;font:press.font;color:press.quiet?press.look.accent:press.look.canvas;horizontalAlignment:Text.AlignHCenter;verticalAlignment:Text.AlignVCenter;wrapMode:Text.Wrap}
 background:Rectangle{
  opacity:press.enabled||press.quiet?1:.45
  radius:6;color:press.quiet?(press.down?press.look.tint:press.hovered?press.look.bar:press.ground):press.down?Qt.darker(press.look.accent,1.15):press.look.accent
  border.width:press.quiet?1:0;border.color:press.look.edge
  Rectangle{visible:press.visualFocus;anchors.fill:parent;anchors.margins:-3;color:"transparent";radius:9;border.width:2;border.color:press.look.accent}
 }
 Keys.onReturnPressed:click()
 Keys.onEnterPressed:click()
}
