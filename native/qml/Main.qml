import QtQuick
import QtQuick.Controls
ApplicationWindow {
 width: 760; height: 800
 minimumWidth: 320; minimumHeight: 360
 visible: true
 title: "GoreeMark • Local form"
 Loader { anchors.fill: parent; sourceComponent: viewerMode ? viewer : form }
 Component{id:viewer;DocumentView{controller:formController}}
 Component{id:form;FormView{controller:formController}}
}
