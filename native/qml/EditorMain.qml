import QtQuick
import QtQuick.Controls
ApplicationWindow{
 id:window
 required property var controller
 property bool discardApproved:false
 width:1100;height:780;minimumWidth:320;minimumHeight:420;visible:true
 title:controller.dirty?"GoreeMark Editor · Unsaved changes":"GoreeMark Editor"
 onClosing:function(event){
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
 EditorView{anchors.fill:parent;controller:window.controller}
}
