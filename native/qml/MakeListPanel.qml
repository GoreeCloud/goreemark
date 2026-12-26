import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Dialogs
Panel{
 id:page
 required property var controller
 name:"makeList";heading:"Make a list";cameFrom:"lists";cameFromName:"lists of versions"
 property var records:[]
 property url destination;property url recordIdentity
 property alias recipient:listKey.text
 readonly property int sealedCount:records.filter(r=>r.toString().endsWith(".age")).length
 // Locked versions need a locked list, and the others an open one.
 readonly property bool sealed:records.length>0&&sealedCount===records.length
 readonly property bool mixed:sealedCount>0&&!sealed
 onSealedChanged:destination=""
 onClosed:{records=[];destination="";recordIdentity="";recipient=""}
 function make(){
  const to=destination,list=records,key=recordIdentity,who=recipient,locked=sealed
  close()
  if(locked)controller.createEncryptedCatalog(to,list,key,who);else controller.createCatalog(to,list)
 }
 Section{
  look:page.look
  Words{look:page.look;soft:true;text:"Choose up to 32 versions from one folder that only you can open. The list goes in the same folder."}
  Notice{look:page.look;problem:true;text:page.mixed?"Choose only locked versions, or only versions that aren’t locked.":page.records.length>32?"Choose at most 32 versions.":"";Layout.topMargin:12}
  Repeater{
   objectName:"chosenVersions";model:page.records
   delegate:ColumnLayout{
    id:one
    required property int index
    required property var modelData
    spacing:0;Layout.fillWidth:true
    RowLayout{
     Layout.fillWidth:true;Layout.minimumHeight:48
     Words{look:page.look;text:page.host.title(one.modelData)}
     RoundPress{look:page.look;kind:"close";says:"Remove "+page.host.title(one.modelData);Layout.rightMargin:-12;onClicked:page.records=page.records.filter((r,i)=>i!==one.index)}
    }
    Rectangle{Layout.fillWidth:true;implicitHeight:1;color:page.look.line}
   }
  }
  Press{objectName:"chooseVersions";look:page.look;quiet:page.records.length>0;text:page.records.length>0?"Choose others":"Choose versions";Layout.topMargin:14;onClicked:catalogRecords.open()}
 }
 Section{
  look:page.look;last:true
  ColumnLayout{
   visible:page.sealed;spacing:0;Layout.fillWidth:true;Layout.bottomMargin:8
   Words{look:page.look;size:17;strong:true;heading:true;text:"This list will be locked"}
   Words{look:page.look;soft:true;Layout.topMargin:4;text:"Its versions are locked, so the list is too. Use a public key that belongs to you, or you can’t open the list."}
   Fact{look:page.look;label:"Version key";known:page.recordIdentity.toString()!=="";value:known?page.host.fileName(page.recordIdentity):"Not chosen yet";action:known?"Change":"Choose";onChosen:encryptedCatalogRecordKey.open()}
   KeysField{id:listKey;look:page.look;keysName:"catalogRecipient";label:"Public key for the list"}
  }
  Words{visible:!page.sealed;look:page.look;soft:true;text:"The list isn’t locked. Anyone who opens it can see the names of your versions, but not what is in them."}
  Fact{look:page.look;label:"Save as";known:page.destination.toString()!=="";value:known?page.host.title(page.destination):"Not chosen yet";action:known?"Change":"Choose";actionEnabled:page.records.length>0&&!page.mixed;onChosen:(page.sealed?encryptedCatalogDestination:catalogDestination).open()}
  Press{objectName:"confirmCatalogCreate";look:page.look;text:"Make the list";Layout.topMargin:16
   enabled:page.records.length>0&&page.records.length<=32&&!page.mixed&&page.destination.toString()!==""&&(!page.sealed||page.recordIdentity.toString()!==""&&page.recipient.trim().length>0&&page.recipient.length<=128)&&!controller.busy
   onClicked:page.make()}
 }
 FileDialog{id:catalogRecords;title:"Choose versions";fileMode:FileDialog.OpenFiles;nameFilters:["Versions (*.gmdrev *.gmdrev.age)"];onAccepted:page.records=selectedFiles}
 FileDialog{id:catalogDestination;title:"Save the list";fileMode:FileDialog.SaveFile;nameFilters:["Lists (*.gmdcat)"];defaultSuffix:"gmdcat";onAccepted:page.destination=selectedFile}
 FileDialog{id:encryptedCatalogDestination;title:"Save the locked list";fileMode:FileDialog.SaveFile;nameFilters:["Locked lists (*.gmdcat.age)"];defaultSuffix:"gmdcat.age";onAccepted:page.destination=selectedFile}
 FileDialog{id:encryptedCatalogRecordKey;title:"Choose the key file that opens the versions";fileMode:FileDialog.OpenFile;onAccepted:page.recordIdentity=selectedFile}
}
