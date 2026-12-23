import QtQuick
import QtQuick.Controls
ApplicationWindow {
 id: window
 readonly property var starter: launcher
 width: 760; height: 800
 minimumWidth: 320; minimumHeight: 360
 visible: true
 title: viewerMode ? "GoreeMark Viewer" : "GoreeMark • Local form"
 Loader { anchors.fill: parent; sourceComponent: launcher && !launcher.controller ? start : viewerMode ? viewer : form }
 Component{id:viewer;DocumentView{controller:launcher ? launcher.controller : formController}}
 Component{id:start;StartView{
  launcher:window.starter;heading:"GoreeMark Viewer"
  explanation:"Read .gmd documents and .gmdx packages. They stay on this computer and are never changed."
  filters:["GoreeMark (*.gmd *.gmdx)"]
 }}
 Component{id:form;FormView{controller:formController}}
}
