import QtQuick
import QtQuick.Controls
// A small action beside a line, such as Change.
Button{
 id:press
 required property var look
 implicitHeight:look.tall(44);leftPadding:10;rightPadding:10;font.pixelSize:look.px(15);opacity:enabled?1:.45
 contentItem:Label{text:press.text;font:press.font;color:press.look.accent;verticalAlignment:Text.AlignVCenter}
 background:Rectangle{radius:6;color:press.down||press.hovered?press.look.tint:"transparent";border.width:press.visualFocus?2:0;border.color:press.look.accent}
 Keys.onReturnPressed:click()
 Keys.onEnterPressed:click()
}
