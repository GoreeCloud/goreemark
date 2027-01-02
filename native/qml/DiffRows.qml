import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
// The lines that changed, with a sign and a name for each side, not only a color.
ColumnLayout{
 id:diff
 required property var look
 property var rows:[]
 property string first
 property string second
 property string firstLegend:"− only in "+first
 property string secondLegend:"+ only in "+second
 // The same words on both sides mean that only the line endings differ.
 readonly property bool endings:rows.length>0&&rows.every(r=>rows.some(o=>o.kind!==r.kind&&o.text===r.text))
 visible:rows.length>0;spacing:0;Layout.fillWidth:true
 Rectangle{Layout.fillWidth:true;implicitHeight:1;color:diff.look.line}
 Repeater{
  objectName:"diffRows";model:diff.rows
  delegate:Rectangle{
   required property var modelData
   readonly property bool added:modelData.kind==="added"
   readonly property bool removed:modelData.kind==="removed"
   objectName:"diffRow";Layout.fillWidth:true;implicitHeight:diffText.implicitHeight+16
   color:added?diff.look.plus:removed?diff.look.minus:"transparent"
   Label{x:10;y:8;text:added?"+":removed?"−":"";font.family:"monospace";font.pixelSize:diff.look.px(14);font.bold:true;color:diff.look.ink;Accessible.ignored:true}
   Label{
    id:diffText;objectName:"diffText";x:10+24*diff.look.zoom;y:8;width:parent.width-x-10;font.family:"monospace";font.pixelSize:diff.look.px(14);textFormat:Text.PlainText;wrapMode:Text.WrapAnywhere
    color:added||removed?diff.look.ink:diff.look.soft;text:modelData.text+(diff.endings?"  ("+(modelData.ending==="CRLF"?"Windows":"Linux and Mac")+" line ending)":"")
    Accessible.name:(added?"Only in "+diff.second+": ":removed?"Only in "+diff.first+": ":"In both: ")+(modelData.text||"empty line")
   }
  }
 }
 Rectangle{Layout.fillWidth:true;implicitHeight:1;color:diff.look.line}
 Flow{
  spacing:18;Layout.fillWidth:true;Layout.topMargin:8
  Words{visible:diff.rows.some(r=>r.kind==="removed");look:diff.look;soft:true;size:13;text:diff.firstLegend}
  Words{visible:diff.rows.some(r=>r.kind==="added");look:diff.look;soft:true;size:13;text:diff.secondLegend}
 }
}
