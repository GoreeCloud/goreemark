import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
// What another program put in the file, compared with the text in this window.
Panel{
 id:page
 required property var controller
 name:"other";heading:"What is different"
 readonly property var other:controller.changedFile
 readonly property var difference:other.difference||({})
 readonly property int changed:host.changedLines(difference)
 onShown:controller.compareWithFile()
 onClosed:controller.clearChangedFile()
 Section{
  look:page.look;last:true
  Notice{look:page.look;problem:true;text:page.other.failed?"The text in the file can’t be shown here. Save yours as a copy.":""}
  ColumnLayout{
   visible:!!page.difference.detail;spacing:0;Layout.fillWidth:true
   Words{objectName:"otherSentence";look:page.look;soft:true
    text:"Another program changed the file "+page.host.at(page.other.modified)+". "+(page.difference.identical?"It has the same text as this window.":page.difference.detail==="summary-only"?page.changed+" lines are in the part that changed. That is too much to show here.":page.changed===1?"One line is different.":page.changed+" lines are different.")}
   DiffRows{look:page.look;rows:page.difference.rows||[];first:"the file";second:"your text";Layout.topMargin:14}
  }
  Choices{
   equal:true;Layout.fillWidth:true;Layout.topMargin:18
   Press{objectName:"otherCopy";look:page.look;text:"Save mine as a copy";enabled:controller.valid;Layout.fillWidth:true;onClicked:page.host.saveCopy()}
   Press{objectName:"otherReplace";look:page.look;quiet:true;text:"Put mine in this file";enabled:controller.valid&&!!page.difference.detail;Layout.fillWidth:true;onClicked:controller.saveOverOther()}
  }
  Words{look:page.look;soft:true;Layout.topMargin:12;text:"If you put yours in this file, the other text is kept under Saved versions."}
 }
}
