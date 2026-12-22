import QtQuick
import QtQuick.Controls
ApplicationWindow {
 width: 760; height: 800
 minimumWidth: 320; minimumHeight: 360
 visible: true
 title: "GoreeMark • Local form"
 FormView { anchors.fill: parent; controller: formController }
}
