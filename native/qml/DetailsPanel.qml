import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Dialogs
Panel{
 id:page
 required property var controller
 name:"details";heading:"Document details"
 // read from the visible choice, so the action always matches what is shown
 readonly property string change:controller.documentId===""?"assign":removeId.checked?"remove":"renew"
 function saveTo(file){controller.saveIdentityCopy(file,change)}
 onShown:renewId.checked=true
 onClosed:controller.clearIdentity()
 Section{
  look:page.look
  Fact{look:page.look;label:"Name";known:!controller.unsavedNew;value:known?host.fileName(controller.documentPath):"Not saved yet"}
  Fact{look:page.look;label:"Folder";known:!controller.unsavedNew;value:known?host.folder:"Not saved yet"}
  Fact{look:page.look;label:"Line endings";value:controller.newline==="CRLF"?"Windows":"Linux and Mac"}
  Fact{objectName:"currentIdentity";look:page.look;label:"ID";known:controller.documentId!=="";value:controller.documentId||"None"}
 }
 Section{
  look:page.look;last:true
  Words{look:page.look;size:17;strong:true;heading:true;text:"About the ID"}
  Words{look:page.look;soft:true;Layout.topMargin:4;Layout.bottomMargin:6;text:"It lets you recognize this document after it is renamed or copied. Anyone with two copies can see that they belong together. It doesn’t prove who wrote it."}
  Words{objectName:"assignIdentity";visible:controller.documentId==="";look:page.look;Layout.topMargin:4;text:"This document has no ID. You can save a copy that has one."}
  Pick{id:renewId;objectName:"renewIdentity";visible:controller.documentId!=="";look:page.look;text:"Give a copy a new ID";note:"For a document that goes its own way from here.";checked:true}
  Pick{id:removeId;objectName:"removeIdentity";visible:controller.documentId!=="";look:page.look;text:"Make a copy without an ID";note:"Author, title and other details stay."}
  Words{objectName:"identitySaveFirst";visible:controller.dirty||controller.unsavedNew;look:page.look;soft:true;Layout.topMargin:6;text:"Save your changes first. The copy is made from the saved document."}
  Press{objectName:"confirmIdentity";look:page.look;text:"Save the copy";enabled:!controller.unsavedNew&&controller.valid&&!controller.dirty;Layout.topMargin:12;onClicked:identityDestination.open()}
  Notice{objectName:"identityStatus";look:page.look;problem:controller.identityProblem;text:controller.identityNotice;Layout.topMargin:14}
 }
 FileDialog{id:identityDestination;title:"Save the copy";fileMode:FileDialog.SaveFile;nameFilters:["GoreeMark (*.gmd)"];defaultSuffix:"gmd";onAccepted:page.saveTo(selectedFile)}
}
