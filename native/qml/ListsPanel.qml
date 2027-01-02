import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Dialogs
Panel{
 id:page
 required property var controller
 name:"lists";heading:"Lists of versions";cameFrom:"versions";cameFromName:"saved versions"
 onClosed:{technical.checked=false;controller.clearCatalog()}
 readonly property bool one:!!controller.catalog.catalog_sha256
 readonly property bool sealed:!!controller.catalog.encrypted
 readonly property var entries:controller.catalog.entries||[]
 readonly property var states:controller.catalogStates
 readonly property int bad:states.filter(s=>s.state!=="same").length
 readonly property var words:({same:"Same as when the list was made",changed:"Changed after the list was made",missing:"Not in the folder any more",unreadable:"Damaged, or can’t be opened"})

 Section{
  look:page.look;last:!page.one&&!note.visible
  Words{look:page.look;soft:true;text:"A list remembers exactly how each version looked, so you can see later if one changed or went missing."}
  Choices{
   objectName:"catalogActions";equal:true;Layout.fillWidth:true;Layout.topMargin:12
   Press{objectName:"createCatalog";look:page.look;text:"Make a list";enabled:!controller.busy;Layout.fillWidth:true;onClicked:page.host.show("makeList")}
   Press{objectName:"openCatalog";look:page.look;quiet:true;text:"Open a list";enabled:!controller.busy;Layout.fillWidth:true;onClicked:catalogPicker.open()}
  }
 }
 Section{
  visible:page.one||note.visible;look:page.look;last:true
  Notice{id:note;objectName:"catalogStatus";look:page.look;problem:controller.catalogProblem;text:page.one&&!problem?"":controller.catalogNotice;Layout.bottomMargin:page.one?14:0}
  ColumnLayout{
   visible:page.one;spacing:0;Layout.fillWidth:true
   Words{look:page.look;size:17;strong:true;heading:true;text:page.host.title(controller.catalogFile)+", "+page.entries.length+(page.entries.length===1?" version":" versions")}
   Words{objectName:"catalogSentence";look:page.look;soft:true;Layout.topMargin:2;Layout.bottomMargin:4;text:page.bad>0?(page.bad===1?"One of them needs a look.":page.bad+" of them need a look."):controller.catalogVerified?"All are the same as when the list was made. Who made them is not checked.":"Not checked yet."}
   Repeater{
    objectName:"catalogRows";model:page.entries
    delegate:ColumnLayout{
     id:entry
     required property int index
     required property var modelData
     readonly property string state:page.states.length>index?page.states[index].state:""
     spacing:0;Layout.fillWidth:true
     RowLayout{
      spacing:14;Layout.fillWidth:true;Layout.topMargin:10;Layout.bottomMargin:10
      Mark{zoom:page.look.zoom;visible:entry.state!=="";ink:entry.state==="same"?page.look.good:page.look.accent;kind:entry.state==="same"?"tick":"problem";Layout.alignment:Qt.AlignTop}
      ColumnLayout{
       spacing:0
       Words{objectName:"catalogRecordName";look:page.look;text:page.host.title(entry.modelData.name)}
       Words{objectName:"catalogRecordState";visible:entry.state!=="";look:page.look;soft:entry.state==="same";size:13;text:page.words[entry.state]||""}
      }
     }
     Rectangle{visible:entry.index<page.entries.length-1;Layout.fillWidth:true;implicitHeight:1;color:page.look.line}
    }
   }
   Press{objectName:"verifyCatalog";visible:!page.sealed;look:page.look;quiet:page.states.length>0;text:page.states.length>0?"Check again":"Check the versions";enabled:page.one&&!page.sealed&&!controller.busy;Layout.topMargin:10;onClicked:controller.verifyCatalog()}
   Press{objectName:"verifyEncryptedCatalog";visible:page.sealed;look:page.look;quiet:page.states.length>0;text:page.states.length>0?"Check again":"Check the versions";enabled:page.one&&page.sealed&&!controller.busy;Layout.topMargin:10;onClicked:{catalogKeys.mode="verify";catalogKeys.open()}}
   Technical{
    id:technical;look:page.look;Layout.topMargin:12
    Words{look:page.look;soft:true;size:13;wrapMode:Text.WrapAnywhere;text:(page.sealed?"Encrypted catalog · manifest SHA-256: ":"Catalog SHA-256: ")+(controller.catalog.catalog_sha256||"")}
    Repeater{model:page.entries;delegate:Words{required property var modelData;look:page.look;soft:true;size:13;wrapMode:Text.WrapAnywhere;Layout.topMargin:8
     text:modelData.name+"\nRevision: "+modelData.revision+"\nRecorded parent: "+modelData.parent+"\nRecord SHA-256: "+modelData.file_sha256+"\n"+modelData.bytes+" bytes · "+modelData.lines+" lines · "+modelData.newline}}
   }
  }
 }
 FileDialog{id:catalogPicker;title:"Open a list";fileMode:FileDialog.OpenFile;nameFilters:["Lists (*.gmdcat *.gmdcat.age)"]
  onAccepted:{if(selectedFile.toString().endsWith(".age")){catalogKeys.mode="inspect";catalogKeys.record=selectedFile;catalogKeys.open()}else page.controller.inspectCatalog(selectedFile)}}
 FileDialog{id:catalogKeyPicker;title:"Choose the key file for the list";fileMode:FileDialog.OpenFile;onAccepted:catalogKeys.catalogIdentity=selectedFile}
 FileDialog{id:catalogRecordKeyPicker;title:"Choose the key file for its versions";fileMode:FileDialog.OpenFile;onAccepted:catalogKeys.recordIdentity=selectedFile}
 Ask{
  id:catalogKeys;objectName:"catalogKeys"
  property string mode:"inspect";property url record;property url catalogIdentity;property url recordIdentity
  look:page.look;title:mode==="verify"?"Check the locked versions?":"This list is locked";yes:mode==="verify"?"Check":"Open";yesName:"confirmCatalogKeys"
  ready:catalogIdentity.toString()!==""&&(mode!=="verify"||recordIdentity.toString()!=="")&&!page.controller.busy
  Words{look:page.look;soft:true;text:catalogKeys.mode==="verify"?"Choose the key file for the list and the one that opens its versions. The versions are only checked, not shown or saved. Key files are not remembered.":"Choose the key file that opens it. It is used once and not remembered. The versions in the list stay closed."}
  Rectangle{Layout.fillWidth:true;Layout.topMargin:12;implicitHeight:1;color:page.look.line}
  Fact{look:page.look;label:"List key";known:catalogKeys.catalogIdentity.toString()!=="";value:known?page.host.fileName(catalogKeys.catalogIdentity):"Not chosen yet";action:known?"Change":"Choose";onChosen:catalogKeyPicker.open()}
  Fact{visible:catalogKeys.mode==="verify";look:page.look;label:"Version key";known:catalogKeys.recordIdentity.toString()!=="";value:known?page.host.fileName(catalogKeys.recordIdentity):"Not chosen yet";action:known?"Change":"Choose";onChosen:catalogRecordKeyPicker.open()}
  onAccepted:{if(mode==="verify")page.controller.verifyEncryptedCatalog(catalogIdentity,recordIdentity);else page.controller.inspectEncryptedCatalog(record,catalogIdentity)}
  onClosed:{record="";catalogIdentity="";recordIdentity=""}
 }
}
