import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
ColumnLayout{
 id:field
 required property var look
 property alias text:keys.text
 property string keysName
 property string label:"Public keys, one on each line"
 spacing:6;Layout.fillWidth:true;Layout.topMargin:12
 Words{look:field.look;strong:true;text:field.label}
 TextArea{
  id:keys;objectName:field.keysName;textFormat:TextEdit.PlainText;wrapMode:TextEdit.WrapAnywhere;font.family:"monospace";font.pixelSize:field.look.px(15)
  placeholderText:"age1…";color:field.look.ink;placeholderTextColor:field.look.soft;leftPadding:12;rightPadding:12;topPadding:10;bottomPadding:10
  Layout.fillWidth:true;Layout.preferredHeight:96*field.look.zoom;Accessible.name:field.label
  Keys.onTabPressed:nextItemInFocusChain().forceActiveFocus(Qt.TabFocusReason)
  Keys.onBacktabPressed:nextItemInFocusChain(false).forceActiveFocus(Qt.BacktabFocusReason)
  background:Rectangle{color:field.look.canvas;border.width:keys.activeFocus?2:1;border.color:keys.activeFocus?field.look.accent:field.look.field;radius:6}
 }
}
