import QtQuick
import QtQuick.Layouts
// What just happened. A problem has its own sign and ground, not only a color.
Rectangle{
 id:notice
 required property var look
 property string text
 property bool problem:false
 visible:text!=="";radius:8;color:problem?look.tint:"transparent"
 Layout.fillWidth:true;implicitHeight:inside.implicitHeight+(problem?24:0)
 RowLayout{
  id:inside;spacing:12
  anchors{left:parent.left;right:parent.right;top:parent.top;margins:notice.problem?12:0}
  Mark{zoom:notice.look.zoom;visible:notice.problem;ink:notice.look.accent;kind:"problem";Layout.alignment:Qt.AlignTop}
  Words{look:notice.look;soft:!notice.problem;text:notice.text;Accessible.role:Accessible.AlertMessage}
 }
}
