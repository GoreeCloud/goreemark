import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Dialogs
// One text from before a save, compared with the text in this window.
Panel{
 id:page
 required property var controller
 name:"earlier";heading:one.modified?host.when(one.modified):"An earlier text";cameFrom:"versions";cameFromName:"saved versions"
 property string wanted
 readonly property var one:controller.earlierText
 readonly property var difference:one.difference||({})
 readonly property int changed:host.changedLines(difference)
 // The save that came after it.
 readonly property real replacedAt:{
  const all=controller.earlier,at=all.findIndex(e=>e.id===one.id)
  return at>0?all[at-1].modified:at===0?controller.fileModified:0
 }
 onShown:controller.openEarlier(wanted)
 onClosed:{technical.checked=false;controller.closeEarlier()}
 Section{
  look:page.look;last:true
  Notice{objectName:"earlierNotice";look:page.look;problem:controller.earlierProblem;text:controller.earlierNotice;Layout.bottomMargin:12}
  ColumnLayout{
   visible:!!page.one.id;spacing:0;Layout.fillWidth:true
   Words{objectName:"earlierSentence";look:page.look;soft:true
    text:(page.replacedAt>0?"This was in the file before you saved "+page.host.at(page.replacedAt)+". ":"This was in the file before a save. ")
     +(page.difference.identical?"It is the same as your text now.":page.difference.detail==="summary-only"?page.changed+" lines are in the part that changed. That is too much to show here.":page.changed===1?"One line is different from now.":page.changed+" lines are different from now.")}
   DiffRows{look:page.look;rows:page.difference.rows||[];first:"this text";second:"your text now";Layout.topMargin:14}
   Choices{
    equal:true;Layout.fillWidth:true;Layout.topMargin:18
    Press{objectName:"bringBack";look:page.look;text:"Bring it back";enabled:!!page.one.id&&!page.difference.identical&&!controller.busy;Layout.fillWidth:true;onClicked:{controller.bringBackEarlier();page.host.closePanel()}}
    Press{objectName:"copyEarlier";look:page.look;quiet:true;text:"Save as a new file";enabled:!!page.one.id&&!controller.busy;Layout.fillWidth:true;onClicked:copyPicker.open()}
   }
   Words{look:page.look;soft:true;Layout.topMargin:12;text:"Bringing it back changes the text in this window. The file changes when you save, and Undo still works."}
   Rectangle{Layout.fillWidth:true;Layout.topMargin:18;implicitHeight:1;color:page.look.line}
   Technical{
    id:technical;look:page.look
    Words{objectName:"earlierDetails";look:page.look;soft:true;size:13;wrapMode:Text.WrapAnywhere;text:page.one.id?"Folder: "+controller.earlierFolder+"\nFile: "+page.one.id+"\nRevision: "+page.one.revision:""}
   }
  }
 }
 FileDialog{id:copyPicker;title:"Save the earlier text as a new file";fileMode:FileDialog.SaveFile;nameFilters:["GoreeMark (*.gmd)"];defaultSuffix:"gmd";onAccepted:page.controller.copyEarlier(selectedFile)}
}
