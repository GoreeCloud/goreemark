import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Dialogs
Panel{
 id:page
 required property var controller
 name:"recovery";heading:"Recovery"
 property url chosen
 property string keys
 property int seconds:60
 property string lastAt
 readonly property var pace:[10,30,60,120,300]
 readonly property int keyCount:keys.trim()===""?0:keys.trim().split(/\s+/).length
 readonly property bool prepared:chosen.toString()!==""&&keyCount>0
 readonly property bool canAct:controller.openedSource&&!controller.busy
 function often(s){return s<60?"Every "+s+" seconds":s===60?"Every minute":"Every "+s/60+" minutes"}
 function flip(){if(controller.automaticEnabled)controller.disableAutomatic();else controller.enableAutomatic(chosen,keys,seconds)}
 Connections{
  target:page.controller
  property int seen:0
  function onChanged(){const n=page.controller.automaticCount;if(n!==seen){if(n>0)page.lastAt=new Date().toLocaleTimeString(Qt.locale(),Locale.ShortFormat);seen=n}}
 }

 Section{
  look:page.look
  RowLayout{
   spacing:16;Layout.fillWidth:true
   Words{look:page.look;size:17;strong:true;heading:true;text:"Copies while you write"}
   Toggle{objectName:"automaticRecovery";look:page.look;text:"Copies while you write";on:controller.automaticEnabled;enabled:page.canAct&&!controller.replacementUncertain&&(on||page.prepared);onClicked:page.flip()}
  }
  Words{look:page.look;soft:true;Layout.bottomMargin:4;text:controller.automaticEnabled?"Unsaved work is copied and locked. This stops when you close the window.":page.prepared?"Unsaved work is copied and locked, up to 16 times. Switch it on for this window.":"Unsaved work is copied and locked, up to 16 times. Choose a folder and a key first."}
  Fact{look:page.look;label:"Folder";known:page.chosen.toString()!=="";value:known?page.host.fileName(page.chosen):"Not chosen yet";action:known?"Change":"Choose";actionEnabled:!controller.automaticEnabled;onChosen:autoFolder.open()}
  Fact{look:page.look;label:"Key";known:page.keyCount>0;value:!known?"Not chosen yet":page.keyCount===1?"1 public key":page.keyCount+" public keys";action:known?"Change":"Choose";actionEnabled:!controller.automaticEnabled;onChosen:autoKeysAsk.open()}
  Fact{objectName:"autoPace";look:page.look;label:"How often";value:page.often(page.seconds);action:"Change";actionEnabled:!controller.automaticEnabled;onChosen:page.seconds=page.pace[(page.pace.indexOf(page.seconds)+1)%page.pace.length]}
  RowLayout{
   visible:controller.automaticEnabled;spacing:10;Layout.topMargin:12
   Mark{visible:controller.automaticCount>0;ink:page.look.good}
   Words{objectName:"autoCount";look:page.look;text:controller.automaticCount===0?"On. No copy was needed yet.":controller.automaticCount+" of 16 copies made, the last at "+page.lastAt+"."}
  }
  Notice{objectName:"autoNotice";look:page.look;visible:!controller.automaticEnabled&&text!=="";problem:text.indexOf("Copies are off")<0;text:controller.automaticNotice;Layout.topMargin:12}
 }
 Section{
  look:page.look
  Words{look:page.look;size:17;strong:true;heading:true;text:"Copy it now"}
  Words{look:page.look;soft:true;Layout.topMargin:4;text:controller.dirty?"Anyone who finds an unlocked copy can read it.":"There is nothing unsaved to copy."}
  Choices{
   equal:true;Layout.fillWidth:true;Layout.topMargin:12
   Press{objectName:"encryptedRecovery";look:page.look;text:"Copy, locked";enabled:page.canAct&&controller.dirty;Layout.fillWidth:true;onClicked:encryptedDestination.open()}
   Press{objectName:"plainRecovery";look:page.look;quiet:true;text:"Copy, unlocked";enabled:page.canAct&&controller.dirty;Layout.fillWidth:true;onClicked:checkpointPicker.open()}
  }
  Notice{look:page.look;text:controller.recoveryNotice;Layout.topMargin:12}
 }
 Section{
  look:page.look;last:true
  NextRow{objectName:"restoreRecovery";look:page.look;text:"Bring back a copy";note:"It replaces the text in this window. Your file stays the same.";enabled:page.canAct;onClicked:restorePicker.open()}
  NextRow{objectName:"transactionRecovery";look:page.look;last:true;text:"Was a save cut short?";note:"See what happened and get your text back.";enabled:page.canAct;onClicked:page.host.show("cutShort")}
 }

 FolderDialog{id:autoFolder;title:"Choose a folder for the copies";onAccepted:page.chosen=selectedFolder}
 Ask{
  id:autoKeysAsk;objectName:"autoKeysAsk";look:page.look;title:"Who can open the copies?";yes:"Use these keys";yesName:"confirmAutoKeys";ready:autoKeys.text.trim().length>0&&autoKeys.text.length<=1040
  Words{look:page.look;soft:true;text:"Paste each person’s public key. It starts with “age1”. Add your own too, or you can’t open the copies yourself."}
  KeysField{id:autoKeys;look:page.look;keysName:"autoRecipients"}
  onOpened:autoKeys.text=page.keys
  onAccepted:page.keys=autoKeys.text
 }
 FileDialog{id:checkpointPicker;title:"Save an unlocked recovery copy";fileMode:FileDialog.SaveFile;nameFilters:["Recovery copies (*.gmdrecover)"];defaultSuffix:"gmdrecover";onAccepted:page.controller.checkpointUrl(selectedFile)}
 FileDialog{id:encryptedDestination;title:"Save a locked recovery copy";fileMode:FileDialog.SaveFile;nameFilters:["Locked recovery copies (*.gmdrecover.age)"];defaultSuffix:"gmdrecover.age";onAccepted:{encryptedCopy.chosen=selectedFile;encryptedCopy.open()}}
 Ask{
  id:encryptedCopy;objectName:"encryptedCopyDialog";property url chosen
  look:page.look;title:"Who can open it?";yes:"Lock and copy";yesName:"confirmEncryptedCopy";ready:copyKeys.text.trim().length>0&&copyKeys.text.length<=1040
  Words{look:page.look;soft:true;text:"Paste each person’s public key. It starts with “age1”. Add your own too, or you can’t open it yourself."}
  KeysField{id:copyKeys;look:page.look;keysName:"recoveryRecipients"}
  onAccepted:page.controller.checkpointEncryptedUrl(chosen,copyKeys.text)
  onClosed:{copyKeys.text="";chosen=""}
 }
 FileDialog{id:restorePicker;title:"Choose a recovery copy";fileMode:FileDialog.OpenFile;nameFilters:["Recovery copies (*.gmdrecover *.gmdrecover.age)"]
  onAccepted:{if(selectedFile.toString().endsWith(".age")){encryptedRestore.chosen=selectedFile;encryptedRestore.identity="";encryptedRestore.open()}else{restorePrompt.chosen=selectedFile;restorePrompt.open()}}}
 Ask{
  id:restorePrompt;objectName:"restorePrompt";property url chosen
  look:page.look;title:"Bring this copy back?";yes:"Bring it back";yesName:"confirmRestore"
  Words{look:page.look;soft:true;text:page.controller.dirty?"It replaces the text in this window, and that text isn’t saved. Copy it first if you still need it. Your file stays the same.":"It replaces the text in this window. Your file stays the same."}
  onAccepted:page.controller.restoreUrl(chosen)
 }
 FileDialog{id:identityPicker;title:"Choose the key file";fileMode:FileDialog.OpenFile;onAccepted:encryptedRestore.identity=selectedFile}
 Ask{
  id:encryptedRestore;objectName:"encryptedRestoreDialog";property url chosen;property url identity
  look:page.look;title:"Bring this copy back?";yes:"Bring it back";yesName:"confirmEncryptedRestore";ready:identity.toString()!==""
  Words{look:page.look;soft:true;text:"This copy is locked. Choose the key file that opens it. It replaces the text in this window"+(page.controller.dirty?", and that text isn’t saved. Copy it first if you still need it.":".")+" Your file stays the same."}
  Rectangle{Layout.fillWidth:true;Layout.topMargin:12;implicitHeight:1;color:page.look.line}
  Fact{look:page.look;label:"Key file";known:encryptedRestore.identity.toString()!=="";value:known?page.host.fileName(encryptedRestore.identity):"Not chosen yet";action:known?"Change":"Choose";onChosen:identityPicker.open()}
  onAccepted:page.controller.restoreEncryptedUrl(chosen,identity)
  onClosed:{chosen="";identity=""}
 }
}
