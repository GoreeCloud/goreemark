import QtQuick
import QtQuick.Controls
ApplicationWindow{
 id:window
 // Set by the application menu start. Without it, the controller is given directly.
 property var launcher:null
 property var controller:launcher?launcher.controller:null
 property bool discardApproved:false
 // Follows the desktop. The palette gives every dialog the same colors.
 // The desktop's own answer comes first. Without one, Qt's.
 property QtObject desktop:null
 property bool dark:desktop!==null&&desktop.known?desktop.dark:Application.styleHints.colorScheme===Qt.Dark
 // The desktop's larger text. 1 is the usual size.
 property real textSize:desktop!==null&&desktop.textSize!==undefined?desktop.textSize:1
 color:dark?"#171717":"#FFFFFF"
 palette{
  window:window.dark?"#211F1F":"#FFFFFF";windowText:window.dark?"#F2EDEC":"#2A1512"
  base:window.dark?"#171717":"#FFFFFF";text:window.dark?"#F2EDEC":"#2A1512"
  button:window.dark?"#3D3836":"#F1E7E4";buttonText:window.dark?"#F2EDEC":"#2A1512";brightText:"#FFFFFF"
  light:window.dark?"#3D3836":"#F6EFED";midlight:window.dark?"#3D3836":"#F1E7E4";mid:window.dark?"#8C7C78":"#8F7A75";dark:window.dark?"#6E615E":"#7A655F"
  highlight:window.dark?"#FFA08F":"#B02818";highlightedText:window.dark?"#171717":"#FFFFFF";placeholderText:window.dark?"#C4AFAA":"#6B5550"
 }
 width:1100;height:780;minimumWidth:320;minimumHeight:420;visible:true
 title:controller&&controller.dirty?"GoreeMark Editor · Unsaved changes":"GoreeMark Editor"
 onClosing:function(event){
  if(!controller)return
  if(controller.busy){event.accepted=false;return}
  if(controller.dirty&&!discardApproved){event.accepted=false;closePrompt.open()}
 }
 // The question uses the colors of the editor that asks it.
 readonly property var look:content.item&&content.item.edge!==undefined?content.item:plain
 QtObject{id:plain;property bool dark:window.dark;property real zoom:1;property real room:400;property bool roomy:true;function px(n){return n}function tall(n,lines){return n}property color canvas:"#FFFFFF";property color bar:canvas;property color ink:"#2A1512";property color soft:ink;property color line:ink;property color accent:"#B02818";property color tint:"#FBE4DF";property color edge:accent;property color field:ink;property color good:ink;function fileName(place){return place}function save(){}}
 // Closes after the save that the person asked for has worked, and only then.
 property bool closeAfterSave:false
 readonly property bool savesHere:!!controller&&!controller.unsavedNew&&controller.saveable
 readonly property bool canStillSave:!!controller&&(savesHere?controller.canSave:controller.valid)
 Connections{
  target:window.controller
  function onSavedNow(){if(window.closeAfterSave)Qt.callLater(()=>{if(window.closeAfterSave){window.closeAfterSave=false;window.close()}})}
  function onChanged(){if(window.closeAfterSave&&!window.controller.busy&&!window.controller.saveWaiting&&(window.controller.error!==""||window.controller.saveProblem!==""||!!window.controller.changedFile.revision))window.closeAfterSave=false}
 }
 Connections{target:content.item;ignoreUnknownSignals:true;function onNameRefused(){window.closeAfterSave=false}}
 Ask{
  id:closePrompt;objectName:"closePrompt";look:window.look;title:window.canStillSave?"Save before you close?":"Close without saving?";no:"Keep writing"
  other:"Don’t save";otherName:"discardDraft";yes:window.savesHere||(!!window.controller&&window.controller.unsavedNew)?"Save and close":"Save a copy and close";yesName:"saveAndClose";asks:window.canStillSave
  Words{look:window.look;soft:true;text:!window.controller?"":(window.controller.unsavedNew?"Your new document":"“"+window.look.fileName(window.controller.documentPath)+"”")+" has changes that aren’t saved."+(window.canStillSave?"":" The text needs a correction before it can be saved. You can make a recovery copy under More.")}
  onAccepted:{window.closeAfterSave=true;window.look.save()}
  onOtherChosen:{window.discardApproved=true;window.close()}
 }
 Loader{id:content;anchors.fill:parent;sourceComponent:window.controller?editing:start}
 Component{id:editing;EditorView{controller:window.controller;dark:window.dark;textSize:window.textSize}}
 Component{id:start;StartView{
  launcher:window.launcher;heading:"GoreeMark Editor"
  explanation:"Write and edit .gmd documents. Save updates the same file, and the text from before is kept."
  filters:["GoreeMark (*.gmd)"]
  dark:window.dark;textSize:window.textSize
 }}
}
