import QtQuick
import QtQuick.Controls
ApplicationWindow{
 width:1100;height:780;minimumWidth:320;minimumHeight:420;visible:true;title:"GoreeMark Editor"
 EditorView{anchors.fill:parent;controller:editorController}
}
