import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
// A line of text in a panel. Names and engine replies are never read as markup.
Label{
 id:words
 required property var look
 property bool soft:false
 property int size:15
 property bool strong:false
 property bool heading:false
 color:soft?look.soft:look.ink;font.pixelSize:look.px(size);font.weight:strong?Font.Bold:Font.Normal
 wrapMode:Text.Wrap;textFormat:Text.PlainText;Layout.fillWidth:true
 Accessible.role:heading?Accessible.Heading:Accessible.StaticText;Accessible.name:text
}
