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
 RowLayout{
  spacing:12;Layout.fillWidth:true;Layout.minimumHeight:48
  Words{look:fact.look;soft:true;text:fact.label;Layout.fillWidth:false;Layout.preferredWidth:100}
  Words{look:fact.look;soft:!fact.known;text:fact.value;wrapMode:Text.Wrap;Layout.topMargin:6;Layout.bottomMargin:6}
  TextPress{visible:fact.action!=="";look:fact.look;text:fact.action;enabled:fact.actionEnabled;Accessible.name:fact.action+", "+fact.label;Layout.rightMargin:-10;onClicked:fact.chosen()}
 }
 Rectangle{Layout.fillWidth:true;implicitHeight:1;color:fact.look.line}
}
