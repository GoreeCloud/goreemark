import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Dialogs
// What a program shows before a document is open.
Pane{
 id:root
 required property var launcher
 required property string heading
 required property string explanation
 required property var filters
 property bool dark:Application.styleHints.colorScheme===Qt.Dark
 readonly property color canvas:dark?"#171717":"#FFFFFF"
 readonly property color ink:dark?"#F2EDEC":"#2A1512"
 readonly property color soft:dark?"#C4AFAA":"#6B5550"
 readonly property color accent:dark?"#FFA08F":"#B02818"
 // Written as a problem too, because the color is close to the button.
 readonly property color problem:ink
 readonly property color tint:dark?"#43241E":"#FBE4DF"
 // A short window needs its room for the message and the button.
 readonly property bool compact:height<480*zoom
 // Larger text, as the desktop asks for it. A very small window has no room for the largest bars and
 // buttons, so there they grow less. Headings grow by the same step as the text, not by the same share.
 property real textSize:1
 readonly property real zoom:Math.max(1,Math.min(textSize,width/213,height/320))
 function px(n){return Math.round(n<=16?n*zoom:n+16*(zoom-1))}
 // A height that was made for a number of lines of usual text.
 function tall(n,lines){return Math.round(n+18*(lines||1)*(zoom-1))}
 padding:compact?16:24
 // The window gives the size. Following the wrapped buttons instead would make a loop.
 implicitWidth:640;implicitHeight:480
 background:Rectangle{color:root.canvas}
 function choose(){if(!launcher.busy){launcher.dismiss();picker.open()}}
 Shortcut{sequences:[StandardKey.Open];onActivated:root.choose()}
 Shortcut{sequences:[StandardKey.New];enabled:root.launcher.canCreate;onActivated:root.launcher.createNew()}
 component StartButton:Button{
  id:action
  property bool quiet:false
  signal chosen()
  enabled:!root.launcher.busy;font.pixelSize:root.px(16)
  leftPadding:20;rightPadding:20;implicitHeight:root.tall(root.compact?44:48)
  contentItem:Label{text:action.text;font:action.font;color:action.quiet?root.accent:root.canvas;horizontalAlignment:Text.AlignHCenter;verticalAlignment:Text.AlignVCenter;elide:Text.ElideRight}
  background:Rectangle{
   color:action.quiet?(action.down?Qt.alpha(root.accent,.15):"transparent"):action.down?Qt.darker(root.accent,1.15):root.accent
   border.width:action.quiet?1:0;border.color:root.accent;radius:6;opacity:action.enabled?1:.6
   Rectangle{visible:action.visualFocus;anchors.fill:parent;anchors.margins:-4;color:"transparent";radius:10;border.width:2;border.color:root.accent}
  }
  onClicked:chosen()
  Keys.onReturnPressed:chosen()
  Keys.onEnterPressed:chosen()
 }
 FileDialog{id:picker;objectName:"startPicker";title:"Open a document";fileMode:FileDialog.OpenFile;nameFilters:root.filters;onAccepted:root.launcher.open(selectedFile)}
 ScrollView{
  id:scroll
  anchors.fill:parent;contentWidth:availableWidth;clip:true
  ColumnLayout{
   width:scroll.availableWidth;spacing:0
   Item{Layout.preferredHeight:Math.max(0,(scroll.availableHeight-content.implicitHeight)*.42)}
   ColumnLayout{
    id:content;spacing:root.compact?10:16
    Layout.fillWidth:true;Layout.maximumWidth:440*root.zoom;Layout.alignment:Qt.AlignHCenter
    Image{objectName:"startIcon";source:"qrc:/goreemark/com.goreecloud.goreemark.svg";sourceSize:Qt.size(96,96);Layout.preferredWidth:root.compact?48:96;Layout.preferredHeight:root.compact?48:96;Accessible.ignored:true}
    Label{objectName:"startHeading";text:root.heading;font.pixelSize:root.px(root.compact?24:28);font.weight:Font.DemiBold;color:root.ink;wrapMode:Text.Wrap;Layout.fillWidth:true;Accessible.role:Accessible.Heading;Accessible.name:text}
    // A refused file replaces the explanation, so the message is in sight in a small window too.
    Label{objectName:"startProblem";visible:text!=="";text:root.launcher.problem;color:root.problem;leftPadding:10;rightPadding:10;topPadding:8;bottomPadding:8;font.pixelSize:root.px(16);wrapMode:Text.Wrap;textFormat:Text.PlainText;Layout.fillWidth:true;Accessible.role:Accessible.AlertMessage;Accessible.name:text;background:Rectangle{color:root.tint;radius:6}}
    Label{objectName:"startExplanation";visible:root.launcher.problem==="";text:root.explanation;font.pixelSize:root.px(16);color:root.soft;wrapMode:Text.Wrap;Layout.fillWidth:true}
    Flow{
     objectName:"startActions";spacing:10;Layout.fillWidth:true;Layout.topMargin:4
     StartButton{id:openButton;objectName:"startOpen";focus:true;text:root.launcher.busy?"Opening…":"Open a document…";onChosen:root.choose()}
     StartButton{objectName:"startNew";visible:root.launcher.canCreate;quiet:true;text:"New document";onChosen:root.launcher.createNew()}
    }
   }
  }
 }
}
