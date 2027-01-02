import QtQuick
import QtQuick.Controls
ApplicationWindow {
 id: window
 readonly property var starter: launcher
 // The desktop's own answer comes first. Without one, Qt's.
 property QtObject desktop:null
 property bool dark:desktop!==null&&desktop.known?desktop.dark:Application.styleHints.colorScheme===Qt.Dark
 // The desktop's larger text. 1 is the usual size.
 property real textSize:desktop!==null&&desktop.textSize!==undefined?desktop.textSize:1
 width: 760; height: 800
 minimumWidth: 320; minimumHeight: 360
 visible: true
 title: viewerMode ? "GoreeMark Viewer" : "GoreeMark • Local form"
 Loader { anchors.fill: parent; sourceComponent: launcher && !launcher.controller ? start : viewerMode ? viewer : form }
 Component{id:viewer;DocumentView{dark:window.dark;textSize:window.textSize;controller:launcher ? launcher.controller : formController}}
 Component{id:start;StartView{
  dark:window.dark;textSize:window.textSize;launcher:window.starter;heading:"GoreeMark Viewer"
  explanation:"Read .gmd documents and .gmdx packages. They stay on this computer and are never changed."
  filters:["GoreeMark (*.gmd *.gmdx)"]
 }}
 Component{id:form;FormView{dark:window.dark;textSize:window.textSize;controller:formController}}
}
