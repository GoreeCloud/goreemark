import QtQuick
import QtQuick.Controls
ApplicationWindow{
 id:window
 // Set by the application menu start. Without it, the controller is given directly.
 property var launcher:null
 property var controller:launcher?launcher.controller:null
 property bool discardApproved:false
 // Follows the desktop. The palette gives every dialog the same colors.
 property bool dark:Application.styleHints.colorScheme===Qt.Dark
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
 Dialog{
  id:closePrompt;objectName:"closePrompt";title:"Unsaved changes";modal:true;anchors.centerIn:parent;width:Math.min(420,window.width-24);height:Math.min(280,window.height-24)
  standardButtons:Dialog.Cancel
  contentItem:Label{text:"Your draft is not saved as a document. Keep editing to save a copy or create a recovery copy, or explicitly discard it.";wrapMode:Text.Wrap}
  footer:DialogButtonBox{
   Button{text:"Keep editing";DialogButtonBox.buttonRole:DialogButtonBox.RejectRole;onClicked:closePrompt.close()}
   Button{objectName:"discardDraft";text:"Discard and close";DialogButtonBox.buttonRole:DialogButtonBox.DestructiveRole;onClicked:{window.discardApproved=true;closePrompt.close();window.close()}}
  }
 }
 Loader{anchors.fill:parent;sourceComponent:window.controller?editing:start}
 Component{id:editing;EditorView{controller:window.controller;dark:window.dark}}
 Component{id:start;StartView{
  launcher:window.launcher;heading:"GoreeMark Editor"
  explanation:"Write and edit .gmd documents. Saving makes a new copy unless you choose to replace the original."
  filters:["GoreeMark (*.gmd)"]
  dark:window.dark
 }}
}
