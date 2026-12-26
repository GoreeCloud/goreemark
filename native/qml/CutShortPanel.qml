import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Dialogs
Panel{
 id:page
 required property var controller
 name:"cutShort";heading:"A save was cut short";cameFrom:"recovery";cameFromName:"recovery"
 onClosed:{technical.checked=false;controller.clearTransaction()}
 readonly property var note:controller.transactionIntent
 readonly property var seen:controller.transactionInspection
 readonly property bool noted:!!note.record_sha256
 readonly property bool looked:!!seen.pattern
 readonly property string sourceState:looked?seen.source.state:""
 readonly property string backupState:looked?seen.backup.state:""
 readonly property string stageState:looked?seen.stage.state:""
 readonly property bool fromSource:stageState==="candidate"&&sourceState==="original"
 readonly property bool fromBackup:stageState==="candidate"&&backupState==="original"
 readonly property var result:!looked?["",""]
  :sourceState==="candidate"?["The save was finished","Your file already has the new text."]
  :sourceState==="original"&&stageState==="candidate"?["Nothing is lost","Your file still has the old text. The new text was written, but never took its place."]
  :sourceState==="original"?["Your file has the old text","The new text is not there. Look for a recovery copy of it."]
  :fromBackup?["Your file needs a look","It has neither the old nor the new text, but both are there."]
  :["These files don’t match the note","They were changed or moved after the save. Look at each one yourself before you do anything."]
 function says(state,which){return state==="original"?(which==="source"?"Your file, with the old text":"A backup of the old text"):state==="candidate"?(which==="stage"?"Complete, and safe to bring back":which==="source"?"Your file, with the new text":"Has the new text, not the old"):state==="missing"?(which==="stage"?"Not there. It is removed after a finished save":"Not there"):"Has other text than the note says"}

 Section{
  visible:!page.looked;look:page.look;last:true
  Words{look:page.look;soft:true;text:"Saving over the original leaves a safety note first. If the power went out, open that note to see what happened. Nothing is changed while you look."}
  Notice{objectName:"transactionNotice";look:page.look;problem:controller.transactionProblem;text:controller.transactionNotice;Layout.topMargin:12}
  ColumnLayout{
   visible:page.noted;spacing:0;Layout.fillWidth:true;Layout.topMargin:8
   Fact{look:page.look;label:"Your file";value:page.note.source||""}
   Fact{look:page.look;label:"Backup";value:page.note.backup||""}
   Fact{look:page.look;label:"New text";value:page.note.stage?"In the same folder, under a hidden name":""}
  }
  Choices{
   id:next;room:parent.width;Layout.fillWidth:stacked;Layout.topMargin:14
   Press{objectName:"inspectTransaction";visible:page.noted;look:page.look;text:"Look at these files";enabled:page.noted&&!controller.busy;Layout.fillWidth:next.stacked;onClicked:controller.inspectReceiptFiles()}
   Press{objectName:"openNote";look:page.look;quiet:page.noted;text:page.noted?"Another note":"Open the safety note";enabled:!controller.busy;Layout.fillWidth:next.stacked;onClicked:receiptPicker.open()}
  }
 }
 Section{
  visible:page.looked;look:page.look
  Words{objectName:"transactionResult";look:page.look;size:20;strong:true;heading:true;text:page.result[0]}
  Words{look:page.look;soft:true;Layout.topMargin:4;text:page.result[1]}
 }
 Section{
  visible:page.looked;look:page.look;last:true
  Repeater{
   model:page.looked?[{name:page.note.source,which:"source",state:page.sourceState,good:page.sourceState==="original"||page.sourceState==="candidate"},{name:page.note.backup,which:"backup",state:page.backupState,good:page.backupState==="original"},{name:"New text",which:"stage",state:page.stageState,good:page.stageState==="candidate"||page.stageState==="missing"&&page.sourceState==="candidate"}]:[]
   delegate:RowLayout{
    id:file
    required property var modelData
    spacing:14;Layout.fillWidth:true;Layout.topMargin:10;Layout.bottomMargin:10
    Mark{ink:file.modelData.good?page.look.good:page.look.accent;kind:file.modelData.good?"tick":"problem";Layout.alignment:Qt.AlignTop}
    ColumnLayout{
     spacing:0
     Words{look:page.look;text:file.modelData.name||""}
     Words{look:page.look;soft:true;size:13;text:page.says(file.modelData.state,file.modelData.which)}
    }
   }
  }
  Press{objectName:"recoverCopy";visible:page.fromSource||page.fromBackup;look:page.look;text:"Get the new text back";enabled:(page.fromSource||page.fromBackup)&&!controller.busy;Layout.topMargin:10;onClicked:{recoveryConfirm.useBackup=!page.fromSource;recoveredPicker.open()}}
  Words{visible:page.fromSource||page.fromBackup;look:page.look;soft:true;Layout.topMargin:10;text:"It is saved as a new file, so nothing you have now is replaced."}
  Rectangle{Layout.fillWidth:true;Layout.topMargin:18;implicitHeight:1;color:page.look.line}
  NextRow{look:page.look;text:"Open another safety note";enabled:!controller.busy;onClicked:receiptPicker.open()}
  Technical{
   id:technical;look:page.look
   Words{objectName:"transactionDetails";look:page.look;soft:true;size:13;wrapMode:Text.WrapAnywhere;text:page.noted?"Source: "+page.note.source+"\nBackup: "+page.note.backup+"\nStage: "+page.note.stage+"\nOriginal SHA-256: "+page.note.before+"\nCandidate SHA-256: "+page.note.after+"\nReceipt SHA-256: "+page.note.record_sha256:""}
   Words{objectName:"transactionStates";look:page.look;soft:true;size:13;Layout.topMargin:8;text:page.looked?"Source: "+page.sourceState+"\nBackup: "+page.backupState+"\nStage: "+page.stageState:""}
  }
 }
 FileDialog{id:receiptPicker;title:"Open a safety note";fileMode:FileDialog.OpenFile;nameFilters:["Safety notes (*.gmdtxn)"];onAccepted:page.controller.readReceipt(selectedFile)}
 FileDialog{id:recoveredPicker;title:"Save the new text";fileMode:FileDialog.SaveFile;nameFilters:["GoreeMark (*.gmd)"];defaultSuffix:"gmd";onAccepted:{recoveryConfirm.chosen=selectedFile;recoveryConfirm.open()}}
 Ask{
  id:recoveryConfirm;objectName:"transactionConfirm";property url chosen;property bool useBackup:false
  look:page.look;title:"Save the new text?";yes:"Save it"
  Words{look:page.look;soft:true;text:"The new file isn’t locked, so anyone who finds it can read it. Your file, the backup and the safety note stay as they are."}
  onAccepted:page.controller.recoverReceiptCopy(chosen,useBackup)
  onClosed:chosen=""
 }
}
