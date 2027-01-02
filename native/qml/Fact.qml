import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
// A label, its value and one way to change it.
ColumnLayout{
 id:fact
 required property var look
 property string label
 property string value
 property bool known:true
 property string action
 property bool actionEnabled:true
 signal chosen()
 spacing:0;Layout.fillWidth:true
 // Beside each other, or one below the other when the words need the room.
 GridLayout{
  columns:fact.look.roomy?3:1;columnSpacing:12;rowSpacing:0;Layout.fillWidth:true;Layout.minimumHeight:48
  Words{look:fact.look;soft:true;text:fact.label;Layout.fillWidth:!fact.look.roomy;Layout.preferredWidth:fact.look.roomy?100*fact.look.zoom:-1;Layout.topMargin:fact.look.roomy?0:8}
  Words{look:fact.look;soft:!fact.known;text:fact.value;wrapMode:Text.Wrap;Layout.topMargin:fact.look.roomy?6:0;Layout.bottomMargin:fact.look.roomy||fact.action===""?6:0}
  TextPress{visible:fact.action!=="";look:fact.look;text:fact.action;enabled:fact.actionEnabled;Accessible.name:fact.action+", "+fact.label;Layout.leftMargin:fact.look.roomy?0:-10;Layout.rightMargin:fact.look.roomy?-10:0;onClicked:fact.chosen()}
 }
 Rectangle{Layout.fillWidth:true;implicitHeight:1;color:fact.look.line}
}
