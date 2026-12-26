import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Dialogs
Panel{
 id:page
 required property var controller
 name:"versions";heading:"Saved versions"
 onClosed:{technical.checked=false;controller.clearHistory()}
 readonly property bool one:!!controller.history.revision
 readonly property bool two:!!controller.comparison.right_revision
 readonly property bool sealed:!!controller.history.encrypted
 readonly property string first:host.title(controller.historyFile)
 readonly property string second:host.title(controller.comparedFile)
 readonly property var rows:controller.comparison.rows||[]
 readonly property int changed:Math.max(controller.comparison.left_changed_lines||0,controller.comparison.right_changed_lines||0)
 // The same words on both sides mean that only the line endings differ.
 readonly property bool endings:rows.length>0&&rows.every(r=>rows.some(o=>o.kind!==r.kind&&o.text===r.text))
 function pick(file){if(file.toString().endsWith(".age")){protectedAction.mode="inspect";protectedAction.record=file;protectedAction.open()}else controller.inspectRevision(file)}

 Section{
  look:page.look
  Words{look:page.look;soft:true;text:controller.unsavedNew?"Save the document first. Then you can save versions of it.":"A version is a snapshot of this document. You can compare it or bring it back later."}
  Choices{
   equal:true;Layout.fillWidth:true;Layout.topMargin:12
   Press{objectName:"revisionSnapshot";look:page.look;text:"Save a version";enabled:!controller.unsavedNew&&controller.valid;Layout.fillWidth:true;onClicked:snapshotPicker.open()}
   Press{objectName:"encryptedRevision";look:page.look;quiet:true;text:"Save it locked";enabled:!controller.unsavedNew&&controller.valid;Layout.fillWidth:true;onClicked:encryptedSnapshotPicker.open()}
  }
 }
 Section{
  look:page.look;last:true
  Notice{objectName:"historyStatus";look:page.look;text:controller.historyProblem?controller.historyNotice:"";problem:true;Layout.bottomMargin:16}
  ColumnLayout{
   visible:!page.one;spacing:4;Layout.fillWidth:true
   Words{look:page.look;size:17;strong:true;heading:true;text:"Look at an earlier version"}
   Words{look:page.look;soft:true;text:"Choose a version that you saved before. To compare two, open the older one first."}
   Press{objectName:"openVersion";look:page.look;quiet:true;text:"Open a version";enabled:!controller.busy;Layout.topMargin:8;onClicked:historyPicker.open()}
  }
  ColumnLayout{
   visible:page.one;spacing:2;Layout.fillWidth:true
   RowLayout{
    spacing:8;Layout.fillWidth:true
    Words{objectName:"historyHeading";look:page.look;size:17;strong:true;heading:true;text:page.two?page.first+" and "+page.second:page.first}
    TextPress{objectName:"openAnother";look:page.look;text:"Open another";enabled:!controller.busy;Layout.rightMargin:-10;onClicked:historyPicker.open()}
   }
   Words{
    objectName:"historySentence";look:page.look;soft:true
    text:!page.two?controller.history.lines+(controller.history.lines===1?" line. ":" lines. ")+controller.historyNotice
     :controller.comparison.identical?"Both are exactly the same."
     :controller.comparison.detail==="summary-only"?page.changed+" lines are in the part that changed. That is too much to show here."
     :page.endings?"Only the line endings are different."
     :page.changed===1?"One line is different. The rest is the same.":page.changed+" lines are in the part that changed. The rest is the same."
   }
   RowLayout{
    visible:!!controller.history.signature_verified;spacing:10;Layout.topMargin:8
    Mark{ink:page.look.good}
    Words{look:page.look;text:"Signed with the key you chose"}
   }
   ColumnLayout{
    visible:page.rows.length>0;spacing:0;Layout.fillWidth:true;Layout.topMargin:12
    Rectangle{Layout.fillWidth:true;implicitHeight:1;color:page.look.line}
    Repeater{
     objectName:"diffRows";model:page.rows
     delegate:Rectangle{
      required property var modelData
      readonly property bool added:modelData.kind==="added"
      readonly property bool removed:modelData.kind==="removed"
      objectName:"diffRow";Layout.fillWidth:true;implicitHeight:diffText.implicitHeight+16
      color:added?page.look.plus:removed?page.look.minus:"transparent"
      Label{x:10;y:8;text:added?"+":removed?"−":"";font.family:"monospace";font.pixelSize:14;font.bold:true;color:page.look.ink;Accessible.ignored:true}
      Label{
       id:diffText;objectName:"diffText";x:34;y:8;width:parent.width-44;font.family:"monospace";font.pixelSize:14;textFormat:Text.PlainText;wrapMode:Text.WrapAnywhere
       color:added||removed?page.look.ink:page.look.soft;text:modelData.text+(page.endings?"  ("+(modelData.ending==="CRLF"?"Windows":"Linux and Mac")+" line ending)":"")
       Accessible.name:(added?"Only in "+page.second+": ":removed?"Only in "+page.first+": ":"In both: ")+(modelData.text||"empty line")
      }
     }
    }
    Rectangle{Layout.fillWidth:true;implicitHeight:1;color:page.look.line}
    Flow{
     spacing:18;Layout.fillWidth:true;Layout.topMargin:8
     Words{look:page.look;soft:true;size:13;text:"− only in "+page.first}
     Words{look:page.look;soft:true;size:13;text:"+ only in "+page.second}
    }
   }
   Press{
    objectName:"compareVersion";look:page.look;quiet:true;text:"Compare with another";enabled:page.one&&!controller.busy;Layout.topMargin:14
    onClicked:if(page.sealed)encryptedComparePicker.open();else comparePicker.open()
   }
  }
  Rectangle{Layout.fillWidth:true;Layout.topMargin:18;implicitHeight:1;color:page.look.line}
  NextRow{objectName:"restoreHistory";visible:!page.sealed&&page.one;look:page.look;text:"Bring back "+page.first+" as a new file";enabled:page.one&&!page.sealed&&!controller.busy;onClicked:historyDestination.open()}
  NextRow{objectName:"exportEncryptedHistory";visible:page.sealed;look:page.look;text:"Bring back "+page.first+" as a new file";note:"The new file isn’t locked.";enabled:page.sealed&&!controller.busy;onClicked:plaintextExportPicker.open()}
  NextRow{objectName:"verifySignedRevision";visible:!page.sealed;look:page.look;text:page.one?"Check who signed it":"Check who signed a version";enabled:!controller.busy
   onClicked:{if(page.one&&!page.sealed)signedRevision.record=controller.historyUrl;signedRevision.open()}}
  NextRow{objectName:"verifySignedHistory";look:page.look;text:"Check several signed versions";enabled:!controller.busy;onClicked:page.host.show("signed")}
  NextRow{objectName:"revisionCatalogs";look:page.look;text:"Lists of versions";last:!page.one;enabled:!controller.busy;onClicked:page.host.show("lists")}
  Technical{
   id:technical;objectName:"historyTechnical";look:page.look;visible:page.one
   Words{objectName:"historyDetails";look:page.look;soft:true;size:13;wrapMode:Text.WrapAnywhere
    text:page.one?"Revision: "+controller.history.revision+"\nSignature: "+(controller.history.signature_verified?"verified · signer "+controller.history.signer:"not checked")+"\nDocument ID: "+(controller.history.document_id||"none")+"\nRecorded parent: "+controller.history.parent+"\n"+controller.history.bytes+" bytes · "+controller.history.lines+" lines · "+controller.history.newline:""}
   Words{objectName:"historyComparison";visible:page.two;look:page.look;soft:true;size:13;wrapMode:Text.WrapAnywhere;Layout.topMargin:8
    text:page.two?(controller.comparison.identical?"Identical source bytes":"Changed line span: "+controller.comparison.left_changed_lines+" → "+controller.comparison.right_changed_lines)+"\nCommon prefix: "+controller.comparison.common_prefix_lines+" · suffix: "+controller.comparison.common_suffix_lines+"\nOther revision: "+controller.comparison.right_revision+"\n"+(controller.comparison.same_recorded_parent?"Same recorded parent":"Different recorded parents")+"\n"+(controller.comparison.same_document===true?"Same document ID (not proof of origin)":controller.comparison.same_document===false?"Different document IDs":"Document match unknown"):""}
  }
 }

 FileDialog{id:snapshotPicker;title:"Save a version";fileMode:FileDialog.SaveFile;nameFilters:["Versions (*.gmdrev)"];defaultSuffix:"gmdrev";onAccepted:{snapshotConfirm.chosen=selectedFile;snapshotConfirm.open()}}
 Ask{
  id:snapshotConfirm;objectName:"snapshotConfirm";property url chosen
  look:page.look;title:"Save a version anyone can read?";yes:"Save version"
  Words{look:page.look;soft:true;text:"This version isn’t locked. Anyone who finds the file can read it. No file you already have is replaced."}
  onAccepted:page.controller.snapshotUrl(chosen)
  onClosed:chosen=""
 }
 FileDialog{id:encryptedSnapshotPicker;title:"Save a locked version";fileMode:FileDialog.SaveFile;nameFilters:["Locked versions (*.gmdrev.age)"];defaultSuffix:"gmdrev.age";onAccepted:{encryptedSnapshot.chosen=selectedFile;encryptedSnapshot.open()}}
 Ask{
  id:encryptedSnapshot;objectName:"encryptedSnapshot";property url chosen
  look:page.look;title:"Who can open it?";yes:"Lock and save";yesName:"confirmEncryptedSnapshot";ready:revisionKeys.text.trim().length>0&&revisionKeys.text.length<=1040
  Words{look:page.look;soft:true;text:"Paste each person’s public key. It starts with “age1”. Add your own too, or you can’t open it yourself."}
  KeysField{id:revisionKeys;look:page.look;keysName:"revisionRecipients"}
  onAccepted:page.controller.snapshotEncryptedRevision(chosen,revisionKeys.text)
  onClosed:{revisionKeys.text="";chosen=""}
 }
 FileDialog{id:historyPicker;title:"Open a version";fileMode:FileDialog.OpenFile;nameFilters:["Versions (*.gmdrev *.gmdrev.age)"];onAccepted:page.pick(selectedFile)}
 FileDialog{id:comparePicker;title:"Compare with another version";fileMode:FileDialog.OpenFile;nameFilters:["Versions (*.gmdrev)"];onAccepted:page.controller.compareRevision(selectedFile)}
 FileDialog{id:encryptedComparePicker;title:"Compare with another locked version";fileMode:FileDialog.OpenFile;nameFilters:["Locked versions (*.gmdrev.age)"];onAccepted:{protectedAction.mode="compare";protectedAction.record=selectedFile;protectedAction.open()}}
 FileDialog{id:historyDestination;title:"Bring it back as a new file";fileMode:FileDialog.SaveFile;nameFilters:["GoreeMark (*.gmd)"];defaultSuffix:"gmd";onAccepted:page.controller.restoreRevision(selectedFile)}
 FileDialog{id:plaintextExportPicker;title:"Bring it back as a new file that isn’t locked";fileMode:FileDialog.SaveFile;nameFilters:["GoreeMark (*.gmd)"];defaultSuffix:"gmd";onAccepted:{protectedAction.mode="export";protectedAction.record=selectedFile;protectedAction.open()}}
 FileDialog{id:leftIdentityPicker;title:"Choose the key file";fileMode:FileDialog.OpenFile;onAccepted:protectedAction.leftIdentity=selectedFile}
 FileDialog{id:rightIdentityPicker;title:"Choose the key file for the other version";fileMode:FileDialog.OpenFile;onAccepted:protectedAction.rightIdentity=selectedFile}
 Ask{
  id:protectedAction;objectName:"protectedAction"
  property string mode:"inspect";property url record;property url leftIdentity;property url rightIdentity
  readonly property bool pair:mode==="compare"
  look:page.look;title:mode==="export"?"Save it unlocked?":pair?"Both versions are locked":"This version is locked"
  yes:mode==="export"?"Save unlocked":pair?"Compare":"Open";yesName:"confirmProtectedAction";ready:leftIdentity.toString()!==""&&(!pair||rightIdentity.toString()!=="")
  Words{look:page.look;soft:true;text:protectedAction.mode==="export"?"Anyone who finds the new file can read it. The locked version stays as it is.":protectedAction.pair?"Choose the key file that opens each one. The lines that changed are shown only here.":"Choose the key file that opens it. It is used once and not remembered."}
  Rectangle{Layout.fillWidth:true;Layout.topMargin:12;implicitHeight:1;color:page.look.line}
  Fact{look:page.look;label:protectedAction.mode==="export"?"New file":"Version";value:page.host.title(protectedAction.record);visible:!protectedAction.pair}
  Fact{look:page.look;label:protectedAction.pair?page.first:"Key file";known:protectedAction.leftIdentity.toString()!=="";value:known?page.host.fileName(protectedAction.leftIdentity):"No key file yet";action:known?"Change":"Choose";onChosen:leftIdentityPicker.open()}
  Fact{visible:protectedAction.pair;look:page.look;label:page.host.title(protectedAction.record);known:protectedAction.rightIdentity.toString()!=="";value:known?page.host.fileName(protectedAction.rightIdentity):"No key file yet";action:known?"Change":"Choose";onChosen:rightIdentityPicker.open()}
  onAccepted:{
   if(mode==="inspect")page.controller.inspectEncryptedRevision(record,leftIdentity)
   else if(pair)page.controller.compareEncryptedRevision(record,leftIdentity,rightIdentity)
   else page.controller.exportEncryptedRevisionPlaintext(record,leftIdentity)
  }
  onClosed:{record="";leftIdentity="";rightIdentity=""}
 }
 FileDialog{id:signedRecordPicker;title:"Choose the version";fileMode:FileDialog.OpenFile;nameFilters:["Versions (*.gmdrev)"];onAccepted:signedRevision.record=selectedFile}
 FileDialog{id:signaturePicker;title:"Choose its signature";fileMode:FileDialog.OpenFile;nameFilters:["Signatures (*.sig)","All files (*)"];onAccepted:signedRevision.signature=selectedFile}
 FileDialog{id:trustedKeyPicker;title:"Choose their public key";fileMode:FileDialog.OpenFile;nameFilters:["Public keys (*.pub)","All files (*)"];onAccepted:signedRevision.trustedKey=selectedFile}
 Ask{
  id:signedRevision;objectName:"signedRevision";property url record;property url signature;property url trustedKey
  look:page.look;title:"Who signed this version?";yes:"Check";yesName:"confirmSignedRevision";ready:record.toString()!==""&&signature.toString()!==""&&trustedKey.toString()!==""&&!page.controller.busy
  Words{look:page.look;soft:true;text:"Get the key from the person directly. A key from the same folder proves nothing. This can’t show when it was signed, or whether a newer version exists."}
  Rectangle{Layout.fillWidth:true;Layout.topMargin:12;implicitHeight:1;color:page.look.line}
  Fact{look:page.look;label:"Version";known:signedRevision.record.toString()!=="";value:known?page.host.title(signedRevision.record):"Not chosen yet";action:known?"Change":"Choose";onChosen:signedRecordPicker.open()}
  Fact{look:page.look;label:"Signature";known:signedRevision.signature.toString()!=="";value:known?page.host.fileName(signedRevision.signature):"Not chosen yet";action:known?"Change":"Choose";onChosen:signaturePicker.open()}
  Fact{look:page.look;label:"Their key";known:signedRevision.trustedKey.toString()!=="";value:known?page.host.fileName(signedRevision.trustedKey):"Not chosen yet";action:known?"Change":"Choose";onChosen:trustedKeyPicker.open()}
  onAccepted:page.controller.inspectSignedRevision(record,signature,trustedKey)
  onClosed:{record="";signature="";trustedKey=""}
 }
}
