import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Pane {
 id: root
 required property var controller
 property bool dark: Application.styleHints.colorScheme===Qt.Dark
 readonly property color canvas: dark?"#161818":"#F7F7F7"
 readonly property color surface: dark?"#242828":"#FFFFFF"
 readonly property color ink: dark?"#ECEEEE":"#202020"
 readonly property color soft: dark?"#A9B1B2":"#525252"
 readonly property color accent: dark?"#7FD3DE":"#00697A"
 readonly property color line: dark?"#3A3F40":"#D2D2D2"
 readonly property color problem: dark?"#FFB4AB":"#B3261E"
 // Larger text, as the desktop asks for it. Headings grow by the same step as the text.
 property real textSize: 1
 function px(n) { return Math.round(n<=16 ? n*textSize : n+16*(textSize-1)) }
 function tall(n) { return Math.round(n+18*(textSize-1)) }
 readonly property Label usual: Label { font: Application.font }
 Binding { target: root; property: "font.pixelSize"; when: root.textSize>1; value: root.px(Math.min(15,usual.fontInfo.pixelSize)) }
 padding: 0
 palette.window: canvas
 palette.base: surface
 palette.text: ink
 palette.windowText: ink
 palette.button: surface
 palette.buttonText: ink
 palette.highlight: accent
 palette.highlightedText: canvas
 palette.mid: soft
 palette.midlight: line
 palette.dark: accent
 background: Rectangle { color: root.canvas }
 function current(name) {
   let v = controller.values[name]
   return v ? v.value : ""
 }
 ScrollView {
  anchors.fill: parent
  contentWidth: availableWidth
  clip: true
  ColumnLayout {
   width: Math.max(0, parent.width)
   spacing: 16
   ColumnLayout {
    Layout.fillWidth: true; Layout.leftMargin: 20; Layout.rightMargin: 20; Layout.topMargin: 16
    spacing: 6
    Label { text: controller.schema.title || "Document form"; textFormat: Text.PlainText; wrapMode: Text.Wrap; font.pixelSize: root.px(24); font.bold: true; Layout.fillWidth: true }
    Label { text: "Changes stay in this session. Nothing is saved or submitted."; textFormat: Text.PlainText; wrapMode: Text.Wrap; color: root.soft; Layout.fillWidth: true }
   }
   ColumnLayout {
    Layout.fillWidth: true; Layout.leftMargin: 20; Layout.rightMargin: 20; Layout.bottomMargin: 24
    spacing: 16
    Label {
     Layout.fillWidth: true; wrapMode: Text.Wrap; textFormat: Text.PlainText
     text: controller.error || (controller.busy ? "Recalculating…" : controller.ready ? "Ready · offline" : "Opening form…")
     color: controller.error ? root.problem : root.soft
     Accessible.name: text
     objectName: "status"
    }
    Repeater {
     model: controller.schema.fields || []
     delegate: ColumnLayout {
      id: field
      required property var modelData
      Layout.fillWidth: true; spacing: 8
      readonly property var spec: modelData.constraints
      readonly property string fieldName: modelData.name
      readonly property string fieldLabel: modelData.label
      Label { text: field.fieldLabel; textFormat: Text.PlainText; font.bold: true; wrapMode: Text.Wrap; Layout.fillWidth: true }
      Loader {
       id: loader
       Layout.fillWidth: true
       sourceComponent: field.spec.kind==="integer"?integerControl:field.spec.kind==="slider"?sliderControl:field.spec.kind==="checkbox"?checkControl:field.spec.kind==="choice"?choiceControl:textControl
      }
      Component {
       id: integerControl
       SpinBox {
        id: integerBox
        objectName: "input_"+field.fieldName
        Accessible.name: field.fieldLabel
        from: field.spec.min; to: field.spec.max; editable: true
        value: Number(root.current(field.fieldName))
        implicitHeight: root.tall(44)
        enabled: controller.ready && !controller.busy
        onValueModified: controller.setValue(field.fieldName,String(value))
        Connections { target: controller; function onChanged(){ if(!controller.busy) integerBox.value=Number(root.current(field.fieldName)) } }
       }
      }
      Component {
       id: sliderControl
       ColumnLayout {
        Label { text: String(slider.value); textFormat: Text.PlainText }
        Slider {
         id: slider
         objectName: "input_"+field.fieldName
         Accessible.name: field.fieldLabel
         Layout.fillWidth: true; implicitHeight: root.tall(44)
         from: field.spec.min; to: field.spec.max; stepSize: field.spec.step
         snapMode: Slider.SnapAlways
         value: Number(root.current(field.fieldName))
         enabled: controller.ready && !controller.busy
         onMoved: { if(!pressed) controller.setValue(field.fieldName,String(Math.round(value))) }
         onPressedChanged: { if(!pressed && enabled && Math.round(value)!==Number(root.current(field.fieldName))) controller.setValue(field.fieldName,String(Math.round(value))) }
         Connections { target: controller; function onChanged(){ if(!controller.busy) slider.value=Number(root.current(field.fieldName)) } }
        }
       }
      }
      Component {
       id: checkControl
       CheckBox {
        id: checkbox
        objectName: "input_"+field.fieldName
        Accessible.name: field.fieldLabel
        text: "Enabled"; checked: root.current(field.fieldName)==="true"
        implicitHeight: root.tall(44)
        enabled: controller.ready && !controller.busy
        onClicked: controller.setValue(field.fieldName,String(checked))
        Connections { target: controller; function onChanged(){ if(!controller.busy) checkbox.checked=root.current(field.fieldName)==="true" } }
       }
      }
      Component {
       id: choiceControl
       ComboBox {
        id: choice
        objectName: "input_"+field.fieldName
        Accessible.name: field.fieldLabel
        model: field.spec.options
        currentIndex: field.spec.options.indexOf(root.current(field.fieldName))
        implicitHeight: root.tall(44)
        enabled: controller.ready && !controller.busy
        contentItem: Text { text: choice.displayText; textFormat: Text.PlainText; verticalAlignment: Text.AlignVCenter; elide: Text.ElideRight; color: root.ink; leftPadding: 12 }
        delegate: ItemDelegate {
         required property string modelData
         required property int index
         width: choice.width
         contentItem: Text { text: modelData; textFormat: Text.PlainText; color: root.ink; wrapMode: Text.Wrap }
         highlighted: choice.highlightedIndex===index
        }
        onActivated: function(index) { controller.setValue(field.fieldName,field.spec.options[index]) }
        Connections { target: controller; function onChanged(){ if(!controller.busy) choice.currentIndex=field.spec.options.indexOf(root.current(field.fieldName)) } }
       }
      }
      Component {
       id: textControl
       TextField {
        id: editor
        objectName: "input_"+field.fieldName
        Accessible.name: field.fieldLabel
        text: root.current(field.fieldName)
        maximumLength: field.spec.max_bytes
        implicitHeight: root.tall(44)
        enabled: controller.ready && !controller.busy
        onEditingFinished: { if(enabled && text!==root.current(field.fieldName)) controller.setValue(field.fieldName,text) }
        Connections { target: controller; function onChanged(){ if(!controller.busy) editor.text=root.current(field.fieldName) } }
       }
      }
     }
    }
    Rectangle { Layout.fillWidth: true; implicitHeight: 1; color: root.line }
    Label { text: "Calculated results"; font.pixelSize: root.px(20); font.bold: true; Layout.fillWidth: true }
    Repeater {
     model: controller.outputs
     delegate: Label {
      required property var modelData
      required property int index
      objectName: "result_"+index
      text: modelData.value
      textFormat: Text.PlainText
      Accessible.name: "Result "+(index+1)+": "+text
      wrapMode: Text.WrapAnywhere
      font.pixelSize: root.px(18)
      color: root.accent
      Layout.fillWidth: true
     }
    }
    Button { objectName: "reset"; text: "Reset defaults"; Accessible.name: text; implicitHeight: root.tall(44); Layout.fillWidth: true; enabled: controller.ready&&!controller.busy; onClicked: controller.reset() }
   }
  }
 }
}
