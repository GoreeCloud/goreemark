import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Dialogs
Pane{
 id:root
 required property var controller
 padding:12
 FileDialog{
  id:destination;fileMode:FileDialog.SaveFile;nameFilters:["GoreeMark (*.gmd)"];defaultSuffix:"gmd"
  onAccepted:controller.saveUrl(selectedFile)
 }
 FileDialog{
  id:checkpointPicker;fileMode:FileDialog.SaveFile;nameFilters:["Recovery copy (*.gmdrecover)"];defaultSuffix:"gmdrecover"
  onAccepted:controller.checkpointUrl(selectedFile)
 }
 FileDialog{
  id:restorePicker;fileMode:FileDialog.OpenFile;nameFilters:["Recovery copy (*.gmdrecover)"]
  onAccepted:{restorePrompt.chosen=selectedFile;restorePrompt.open()}
 }
 Dialog{
  id:restorePrompt;property url chosen;title:"Restore recovery copy?";modal:true;anchors.centerIn:parent;width:Math.min(380,root.width-24)
  standardButtons:Dialog.Ok|Dialog.Cancel
  Label{text:"This replaces the current in-memory draft only. The original document remains unchanged. Save a recovery copy first if you need this draft.";wrapMode:Text.Wrap}
  onAccepted:controller.restoreUrl(chosen)
 }
 FileDialog{
  id:encryptedDestination;fileMode:FileDialog.SaveFile;nameFilters:["Encrypted recovery (*.gmdrecover.age)"];defaultSuffix:"gmdrecover.age"
  onAccepted:{encryptedCopy.chosen=selectedFile;encryptedCopy.open()}
 }
 Dialog{
  id:encryptedCopy;objectName:"encryptedCopyDialog";property url chosen
  title:"Encrypt recovery copy";modal:true;anchors.centerIn:parent;width:Math.min(430,root.width-24)
  standardButtons:Dialog.Cancel
  onClosed:{recipientText.text="";chosen=""}
  ColumnLayout{
   width:parent.width
   Label{text:"Enter independently trusted classic age public recipients, separated by whitespace. No private key is needed to encrypt. Keep an identity able to recover the draft.";wrapMode:Text.Wrap;Layout.fillWidth:true}
   TextArea{id:recipientText;objectName:"recoveryRecipients";placeholderText:"age1…";textFormat:TextEdit.PlainText;wrapMode:TextEdit.WrapAnywhere;Layout.fillWidth:true;Layout.preferredHeight:100;Accessible.name:"Trusted public age recipients"}
   Button{objectName:"confirmEncryptedCopy";text:"Encrypt and save new copy";Layout.fillWidth:true;enabled:recipientText.text.trim().length>0&&recipientText.text.length<=1040
    onClicked:{controller.checkpointEncryptedUrl(encryptedCopy.chosen,recipientText.text);encryptedCopy.close()}}
  }
 }
 FileDialog{
  id:encryptedPicker;fileMode:FileDialog.OpenFile;nameFilters:["Encrypted recovery (*.gmdrecover.age)"]
  onAccepted:{encryptedRestore.chosen=selectedFile;encryptedRestore.identity="";encryptedRestore.open()}
 }
 FileDialog{id:identityPicker;title:"Choose private age identity";fileMode:FileDialog.OpenFile;onAccepted:encryptedRestore.identity=selectedFile}
 Dialog{
  id:encryptedRestore;objectName:"encryptedRestoreDialog";property url chosen;property url identity
  title:"Restore encrypted recovery?";modal:true;anchors.centerIn:parent;width:Math.min(430,root.width-24)
  standardButtons:Dialog.Cancel
  onClosed:{chosen="";identity=""}
  ColumnLayout{
   width:parent.width
   Label{text:"Choose a private identity file you control. Restoring replaces only the current in-memory draft, not the original document. Save a recovery copy of the current draft first if needed.";wrapMode:Text.Wrap;Layout.fillWidth:true}
   Button{text:encryptedRestore.identity.toString()?"Identity selected · change":"Choose private identity";Layout.fillWidth:true;onClicked:identityPicker.open()}
   Button{objectName:"confirmEncryptedRestore";text:"Decrypt and restore";Layout.fillWidth:true;enabled:encryptedRestore.identity.toString()!==""
    onClicked:{controller.restoreEncryptedUrl(encryptedRestore.chosen,encryptedRestore.identity);encryptedRestore.close()}}
  }
 }
 ColumnLayout{
  anchors.fill:parent
  Label{text:"GoreeMark · source editor";font.pixelSize:24;font.bold:true;Layout.fillWidth:true}
  Label{text:"Local draft. Save a new copy; the original is never overwritten. Plain recovery copies are unencrypted. Choose encrypted recovery for confidential drafts.";wrapMode:Text.Wrap;Layout.fillWidth:true}
  RowLayout{
   Button{text:"Undo";objectName:"undo";enabled:source.canUndo&&!controller.busy;onClicked:source.undo()}
   Button{text:"Redo";objectName:"redo";enabled:source.canRedo&&!controller.busy;onClicked:source.redo()}
   Button{text:"Save copy…";objectName:"save";enabled:controller.valid;onClicked:destination.open()}
  }
  RowLayout{
   Button{text:"Plain recovery…";enabled:controller.openedSource&&!controller.busy&&controller.dirty;onClicked:checkpointPicker.open()}
   Button{text:"Restore plain…";enabled:controller.openedSource&&!controller.busy;onClicked:restorePicker.open()}
   Label{text:controller.dirty?"Unsaved changes":"";Layout.fillWidth:true;wrapMode:Text.Wrap}
  }
  RowLayout{
   Button{text:"Encrypted recovery…";objectName:"encryptedRecovery";enabled:controller.openedSource&&!controller.busy&&controller.dirty;onClicked:encryptedDestination.open()}
   Button{text:"Restore encrypted…";objectName:"restoreEncrypted";enabled:controller.openedSource&&!controller.busy;onClicked:encryptedPicker.open()}
  }
  Label{visible:controller.recoveryNotice!=="";text:controller.recoveryNotice;Layout.fillWidth:true;wrapMode:Text.Wrap;textFormat:Text.PlainText;color:"#064D58"}
  Label{visible:controller.openedSource;text:"Source line endings: "+controller.newline;Layout.fillWidth:true;textFormat:Text.PlainText}
  Label{objectName:"status";text:controller.error||controller.status;wrapMode:Text.Wrap;Layout.fillWidth:true;color:controller.error?"#B3261E":"#064D58";textFormat:Text.PlainText}
  GridLayout{
   Layout.fillWidth:true;Layout.fillHeight:true;columns:root.width<720?1:2
   ScrollView{
    Layout.fillWidth:true;Layout.fillHeight:true;Layout.preferredWidth:1;Layout.preferredHeight:1
    TextArea{
     id:source;objectName:"source";textFormat:TextEdit.PlainText;wrapMode:TextEdit.Wrap
     font.family:"monospace";font.pixelSize:16;selectByMouse:true
     readOnly:!controller.openedSource||controller.busy
     Accessible.name:"GoreeMark source"
     onTextChanged:if(controller.openedSource)controller.update(text)
     Component.onCompleted: if(controller.openedSource) source.text=controller.source
     Connections{target:controller;function onOpened(){source.text=controller.source} function onRestored(text){source.text=text}}
    }
   }
   DocumentView{
    Layout.fillWidth:true;Layout.fillHeight:true;Layout.preferredWidth:1;Layout.preferredHeight:1
    controller:root.controller
   }
  }
 }
}
