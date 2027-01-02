import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Dialogs
Panel{
 id:page
 required property var controller
 name:"signed";heading:"Who signed it";cameFrom:"versions";cameFromName:"saved versions"
 property var items:[]
 property url record;property url signature;property url key
 property bool adding:false
 readonly property var checked:controller.signedChain.entries||[]
 readonly property bool done:checked.length>0
 readonly property bool form:!done||adding
 onClosed:{items=[];record="";signature="";key="";adding=false;technical.checked=false;controller.clearHistory()}

 Section{
  visible:page.done;look:page.look
  Words{objectName:"signedResult";look:page.look;size:20;strong:true;heading:true;text:page.checked.length===1?"This version matches its signature":"All "+page.checked.length+" versions match their signatures"}
  Words{look:page.look;soft:true;Layout.topMargin:4;text:page.checked.length===1?"Add the next version to check that it follows from this one.":"Each one also follows from the version before it."}
 }
 Section{
  visible:page.form;look:page.look
  Words{look:page.look;size:17;strong:true;heading:true;text:"Add a version"}
  Words{look:page.look;soft:true;Layout.topMargin:4;text:"Start with the oldest. Each one must follow from the version before it."}
  Notice{objectName:"signedHistoryStatus";look:page.look;problem:true;text:controller.historyProblem?controller.historyNotice:"";Layout.topMargin:12}
  Fact{look:page.look;label:"Version";known:page.record.toString()!=="";value:known?page.host.title(page.record):"Not chosen yet";action:known?"Change":"Choose";actionEnabled:!controller.busy;onChosen:chainRecordPicker.open()}
  Fact{look:page.look;label:"Signature";known:page.signature.toString()!=="";value:known?page.host.fileName(page.signature):"Not chosen yet";action:known?"Change":"Choose";actionEnabled:!controller.busy;onChosen:chainSignaturePicker.open()}
  Fact{look:page.look;label:"Their key";known:page.key.toString()!=="";value:known?page.host.fileName(page.key):"Not chosen yet";action:known?"Change":"Choose";actionEnabled:!controller.busy;onChosen:chainKeyPicker.open()}
  Choices{
   objectName:"chainActions";equal:true;Layout.fillWidth:true;Layout.topMargin:16
   Press{objectName:"addSignedRevision";look:page.look;text:"Add it";Layout.fillWidth:true;enabled:!controller.busy&&page.items.length<32&&page.record.toString()!==""&&page.signature.toString()!==""&&page.key.toString()!==""
    onClicked:{controller.clearHistory();page.items=page.items.concat([{record:page.record,signature:page.signature,key:page.key}]);page.record="";page.signature="";page.adding=false}}
   Press{objectName:"removeSignedRevision";look:page.look;quiet:true;text:"Remove last";Layout.fillWidth:true;enabled:!controller.busy&&page.items.length>0;onClicked:{controller.clearHistory();page.items=page.items.slice(0,-1)}}
  }
 }
 Section{
  visible:page.items.length>0;look:page.look;last:!page.done
  Words{visible:!page.done;look:page.look;size:17;strong:true;heading:true;text:"Added so far"}
  Repeater{
   model:page.items
   delegate:ColumnLayout{
    id:added
    required property int index
    required property var modelData
    spacing:0;Layout.fillWidth:true
    RowLayout{
     spacing:14;Layout.fillWidth:true;Layout.topMargin:12;Layout.bottomMargin:12
     Mark{zoom:page.look.zoom;visible:page.done;ink:page.look.good;Layout.alignment:Qt.AlignTop}
     ColumnLayout{
      spacing:0
      Words{look:page.look;text:page.host.title(added.modelData.record)}
      Words{look:page.look;soft:true;size:13;text:(page.done?"Signed with ":"Not checked yet, key ")+page.host.fileName(added.modelData.key)}
     }
    }
    Rectangle{visible:added.index<page.items.length-1;Layout.fillWidth:true;implicitHeight:1;color:page.look.line}
   }
  }
  Choices{
   Layout.fillWidth:true;Layout.topMargin:12
   Press{objectName:"confirmSignedHistory";visible:!page.done;look:page.look;text:"Check the signatures";enabled:!controller.busy&&page.items.length>0;onClicked:controller.verifySignedHistory(page.items)}
   Press{objectName:"addMore";visible:page.done&&!page.adding;look:page.look;text:"Add a version";enabled:!controller.busy&&page.items.length<32;Layout.fillWidth:true;onClicked:page.adding=true}
   Press{objectName:"startOver";visible:page.done;look:page.look;quiet:true;text:"Start over";enabled:!controller.busy;Layout.fillWidth:!page.adding;onClicked:{controller.clearHistory();page.items=[];page.record="";page.signature="";page.adding=false}}
  }
 }
 Section{
  visible:page.done;look:page.look;last:true
  Words{look:page.look;size:17;strong:true;heading:true;text:"What this can’t tell you"}
  Words{look:page.look;soft:true;Layout.topMargin:4;text:"When each version was signed, or whether a newer one exists. Get each person’s key from them directly, not from the same folder."}
  Technical{
   id:technical;look:page.look;Layout.topMargin:8
   Repeater{
    objectName:"signedHistoryRows";model:page.checked
    delegate:Words{objectName:"signedHistoryRow";required property int index;required property var modelData
     look:page.look;soft:true;size:13;wrapMode:Text.WrapAnywhere;Layout.bottomMargin:8
     text:"Verified "+(index+1)+" · signer "+modelData.signer+"\nRevision: "+modelData.revision+"\nParent: "+modelData.parent+"\nDocument ID: "+(modelData.document_id||"none")}
   }
  }
 }
 FileDialog{id:chainRecordPicker;title:"Choose the version";fileMode:FileDialog.OpenFile;nameFilters:["Versions (*.gmdrev)"];onAccepted:page.record=selectedFile}
 FileDialog{id:chainSignaturePicker;title:"Choose its signature";fileMode:FileDialog.OpenFile;nameFilters:["Signatures (*.sig)","All files (*)"];onAccepted:page.signature=selectedFile}
 FileDialog{id:chainKeyPicker;title:"Choose their public key";fileMode:FileDialog.OpenFile;nameFilters:["Public keys (*.pub)","All files (*)"];onAccepted:page.key=selectedFile}
}
