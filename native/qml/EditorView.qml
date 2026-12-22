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
 ColumnLayout{
  anchors.fill:parent
  Label{text:"GoreeMark · source editor";font.pixelSize:24;font.bold:true;Layout.fillWidth:true}
  Label{text:"Local draft. Save a new copy; the original is never overwritten. Recovery copies contain unencrypted draft text.";wrapMode:Text.Wrap;Layout.fillWidth:true}
  RowLayout{
   Button{text:"Undo";objectName:"undo";enabled:source.canUndo&&!controller.busy;onClicked:source.undo()}
   Button{text:"Redo";objectName:"redo";enabled:source.canRedo&&!controller.busy;onClicked:source.redo()}
   Button{text:"Save copy…";objectName:"save";enabled:controller.valid;onClicked:destination.open()}
  }
  RowLayout{
   Button{text:"Recovery copy…";enabled:controller.openedSource&&!controller.busy&&controller.dirty;onClicked:checkpointPicker.open()}
   Button{text:"Restore…";enabled:controller.openedSource&&!controller.busy;onClicked:restorePicker.open()}
   Label{text:controller.dirty?"Unsaved changes":"";Layout.fillWidth:true;wrapMode:Text.Wrap}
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
