import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
// One page beside the text. The editor decides which page is open.
Item{
 id:panel
 required property var look
 required property var host
 required property string name
 required property string heading
 property string cameFrom:""
 property string cameFromName:""
 default property alias parts:inside.data
 readonly property bool opened:host.panel===name
 signal shown()
 signal closed()
 visible:opened
 anchors.fill:parent
 function open(){host.show(name)}
 function close(){host.leave(name)}
 ColumnLayout{
  anchors.fill:parent;spacing:0
  RowLayout{
   spacing:0;Layout.fillWidth:true;Layout.leftMargin:panel.cameFrom===""?24:10;Layout.rightMargin:12;Layout.topMargin:12
   RoundPress{objectName:"panelBack";visible:panel.cameFrom!=="";look:panel.look;kind:"back";says:"Back to "+panel.cameFromName;enabled:!panel.host.busy;onClicked:panel.close()}
   Words{look:panel.look;text:panel.heading;size:22;strong:true;heading:true;wrapMode:panel.look.zoom>1?Text.Wrap:Text.NoWrap;elide:panel.look.zoom>1?Text.ElideNone:Text.ElideRight}
   RoundPress{objectName:"panelClose";look:panel.look;kind:"close";says:"Close "+panel.heading;enabled:!panel.host.busy;onClicked:panel.host.closePanel()}
  }
  ScrollView{
   id:scroll;clip:true;contentWidth:availableWidth;Layout.fillWidth:true;Layout.fillHeight:true
   ColumnLayout{id:inside;width:scroll.availableWidth;spacing:0}
  }
 }
}
