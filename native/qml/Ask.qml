import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
// A question that needs an answer before anything else happens.
Dialog{
 id:ask
 required property var look
 property string yes:"OK"
 property string yesName
 property string no:"Cancel"
 // A third answer between the two, when one is needed.
 property string other
 property string otherName
 signal otherChosen()
 property bool asks:true
 property bool ready:true
 property int wide:480
 // With larger text in a low window, the title moves with the words, so that the answers stay in sight.
 readonly property bool low:look.zoom>1&&!!parent&&parent.height<120+300*look.zoom
 default property alias parts:inside.data
 parent:Overlay.overlay;modal:true;anchors.centerIn:parent;padding:24;topPadding:low?20:8;bottomPadding:20
 width:parent?Math.min(wide*look.zoom,parent.width-24):wide;height:parent?Math.min(implicitHeight,parent.height-24):implicitHeight
 closePolicy:Popup.CloseOnEscape
 background:Rectangle{radius:12;color:ask.look.dark?ask.look.bar:ask.look.canvas;border.width:ask.look.dark?1:0;border.color:ask.look.line}
 header:Words{visible:!ask.low;look:ask.look;text:ask.title;size:22;strong:true;heading:true;leftPadding:24;rightPadding:24;topPadding:22}
 contentItem:ScrollView{id:scroll;clip:true;contentWidth:availableWidth;implicitHeight:inside.implicitHeight;ColumnLayout{id:inside;width:scroll.availableWidth;spacing:0
  Words{visible:ask.low;look:ask.look;text:ask.title;size:22;strong:true;heading:true;Layout.bottomMargin:8}
 }}
 footer:Item{
  implicitHeight:answers.implicitHeight+24
  Choices{
   id:answers;room:ask.width-48;width:stacked?room:implicitWidth
   anchors{right:parent.right;top:parent.top;rightMargin:24}
   Press{objectName:"askNo";look:ask.look;quiet:true;text:ask.no;Layout.fillWidth:answers.stacked;onClicked:ask.reject()}
   Press{visible:ask.other!=="";objectName:ask.otherName;look:ask.look;quiet:true;text:ask.other;Layout.fillWidth:answers.stacked;onClicked:{ask.otherChosen();ask.close()}}
   Press{visible:ask.asks;objectName:ask.yesName;look:ask.look;text:ask.yes;Layout.fillWidth:answers.stacked;enabled:ask.ready;onClicked:ask.accept()}
  }
 }
}
