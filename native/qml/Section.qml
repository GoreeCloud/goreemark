import QtQuick
import QtQuick.Layouts
ColumnLayout{
 id:section
 required property var look
 property bool last:false
 default property alias parts:inside.data
 spacing:0;Layout.fillWidth:true
 ColumnLayout{id:inside;spacing:0;Layout.fillWidth:true;Layout.leftMargin:24;Layout.rightMargin:24;Layout.topMargin:16;Layout.bottomMargin:18}
 Rectangle{visible:!section.last;Layout.fillWidth:true;implicitHeight:1;color:section.look.line}
}
