import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Dialogs
Pane{
 id:root
 required property var controller
 readonly property bool busy:controller.busy
 // One panel at a time stands beside the text. "" means none.
 property string panel:""
 readonly property var pages:({versions:versionsPanel,signed:signedPanel,lists:listsPanel,makeList:makeListPanel,recovery:recoveryPanel,cutShort:cutShortPanel,details:detailsPanel})
 function show(name){
  if(controller.busy||!pages[name])return
  if(panel!==""&&pages[name].cameFrom!==panel)closePanel()
  panel=name;pages[name].shown()
 }
 function leave(name){
  if(controller.busy||panel!==name)return
  panel=pages[name].cameFrom;pages[name].closed()
  if(panel==="")source.forceActiveFocus()
 }
 function closePanel(){while(panel!==""&&!controller.busy)leave(panel)}
 function fileName(place){const last=place.toString().replace(/\/+$/,"").split("/").pop();if(!place.toString().startsWith("file:"))return last;try{return decodeURIComponent(last)}catch(e){return last}}
 function title(place){return fileName(place).replace(/(\.gmdrev|\.gmdcat|\.gmdrecover)?(\.age)?$/,"").replace(/\.(gmd|gmdtxn)$/,"")}
 FileDialog{id:destination;title:controller.unsavedNew?"Save the document":"Save a copy";fileMode:FileDialog.SaveFile;nameFilters:["GoreeMark (*.gmd)"];defaultSuffix:"gmd";onAccepted:controller.saveUrl(selectedFile)}
 FileDialog{id:replacementBackup;title:"Name for the backup";fileMode:FileDialog.SaveFile;nameFilters:["GoreeMark (*.gmd)"];defaultSuffix:"gmd";onAccepted:guardedSave.backup=selectedFile}
 FileDialog{id:replacementReceipt;title:"Name for the safety note";fileMode:FileDialog.SaveFile;nameFilters:["Safety notes (*.gmdtxn)"];defaultSuffix:"gmdtxn";onAccepted:guardedSave.receipt=selectedFile}
 Ask{
  id:guardedSave;objectName:"guardedSaveDialog";property url backup;property url receipt
  look:root;wide:520;title:"Save over the original?";yes:"Save over the original";yesName:"confirmGuardedSave"
  ready:replaceConsent.checked&&backup.toString()!==""&&receipt.toString()!==""&&controller.valid&&controller.dirty
  Words{look:root;soft:true;text:"“"+root.fileName(controller.documentPath)+"” gets the text you see now. The old one is kept as a backup."}
  Rectangle{Layout.fillWidth:true;Layout.topMargin:12;implicitHeight:1;color:root.line}
  Fact{look:root;label:"Backup";known:guardedSave.backup.toString()!=="";value:known?root.fileName(guardedSave.backup):"Not chosen yet";action:known?"Change":"Choose";onChosen:replacementBackup.open()}
  Fact{look:root;label:"Safety note";known:guardedSave.receipt.toString()!=="";value:known?root.fileName(guardedSave.receipt):"Not chosen yet";action:known?"Change":"Choose";onChosen:replacementReceipt.open()}
  Words{look:root;soft:true;Layout.topMargin:10;text:"The safety note helps you get your text back if the power goes out while saving."}
  Tick{id:replaceConsent;objectName:"replaceConsent";look:root;Layout.topMargin:8;text:"This folder is on this computer, only I can open it, and nothing else changes it. It isn’t a shared or synced folder."}
  Rectangle{color:root.tint;radius:8;Layout.fillWidth:true;Layout.topMargin:12;implicitHeight:tested.implicitHeight+24;Words{id:tested;look:root;anchors{left:parent.left;right:parent.right;top:parent.top;margins:12}text:"This is still being tested. Use “Save copy” for anything important."}}
  onOpened:{if(backup.toString()==="")backup=controller.beside(" backup.gmd");if(receipt.toString()==="")receipt=controller.beside(".gmdtxn")}
  onAccepted:controller.replaceLocalConfirmed(backup,receipt,replaceConsent.checked)
  onClosed:{backup="";receipt="";replaceConsent.checked=false}
 }
 // Commands. The toolbar and the menu share them, so both are always on or off together.
 readonly property bool open:controller.openedSource&&!controller.busy
 Action{id:undoAction;objectName:"undo";text:"Undo";enabled:source.canUndo&&!controller.locked;onTriggered:source.undo()}
 Action{id:redoAction;objectName:"redo";text:"Redo";enabled:source.canRedo&&!controller.locked;onTriggered:source.redo()}
 Action{id:saveAction;objectName:"save";text:controller.unsavedNew?"Save":"Save copy";shortcut:StandardKey.Save;enabled:controller.valid;onTriggered:destination.open()}
 Action{id:historyAction;objectName:"revisionHistory";text:"Saved versions";enabled:root.open;onTriggered:root.show("versions")}
 Action{id:recoverAction;objectName:"recovery";text:"Recovery";enabled:root.open;onTriggered:root.show("recovery")}
 Action{id:detailsAction;objectName:"documentIdentity";text:"Document details";enabled:root.open;onTriggered:root.show("details")}
 Action{id:replaceAction;objectName:"guardedSave";text:"Save over the original";enabled:!controller.unsavedNew&&controller.valid&&controller.dirty;onTriggered:guardedSave.open()}
 Shortcut{sequences:["Escape"];enabled:root.panel!=="";onActivated:root.leave(root.panel)}
 Shortcut{sequences:["F10"];onActivated:more.popup(moreButton,0,moreButton.height)}
 Shortcut{sequences:["Ctrl+1"];onActivated:root.view("write")}
 Shortcut{sequences:["Ctrl+2"];enabled:root.wide;onActivated:root.view("both")}
 Shortcut{sequences:["Ctrl+3"];onActivated:root.view("read")}

 // GoreeMark's own colors, taken from its icon.
 property bool dark:false
 readonly property color canvas:dark?"#171717":"#FFFFFF"
 readonly property color bar:dark?"#211F1F":"#FAF6F5"
 readonly property color ink:dark?"#F2EDEC":"#2A1512"
 readonly property color soft:dark?"#C4AFAA":"#6B5550"
 readonly property color line:dark?"#3D3836":"#E6DBD8"
 readonly property color accent:dark?"#FFA08F":"#B02818"
 readonly property color tint:dark?"#43241E":"#FBE4DF"
 readonly property bool wide:width>=720
 readonly property color edge:dark?"#8C6E67":"#B98F87"
 readonly property color field:dark?"#8C7C78":"#8F7A75"
 readonly property color good:dark?"#8FD8A8":"#1F6B3B"
 readonly property color plus:dark?"#1C3A28":"#DFF1E5"
 readonly property color minus:dark?"#4A231C":"#FCE6E2"
 // What the person asked for. A narrow window has no room for both, and neither has a wide one with a panel.
 property string wanted:"both"
 readonly property string mode:wide&&panel===""||wanted!=="both"?wanted:"write"
 // In a narrow window the panel is in front of the text, so choosing a view closes it.
 function view(name){if(!wide||name==="both")closePanel();wanted=name}
 readonly property string shownName:controller.unsavedNew?"New document":controller.documentPath.slice(controller.documentPath.lastIndexOf("/")+1)
 readonly property string folder:controller.unsavedNew?"":controller.documentPath.slice(0,controller.documentPath.lastIndexOf("/"))

 component BarButton:Button{
  id:barButton
  property bool primary:false
  property bool chosen:false
  implicitHeight:40;leftPadding:14;rightPadding:14;font.pixelSize:15
  contentItem:Label{text:barButton.text;font:barButton.font;color:barButton.primary?root.canvas:barButton.chosen?root.accent:root.ink;opacity:barButton.enabled||barButton.primary?1:.45;horizontalAlignment:Text.AlignHCenter;verticalAlignment:Text.AlignVCenter;elide:Text.ElideRight}
  background:Rectangle{
   radius:6;color:barButton.primary?(barButton.down?Qt.darker(root.accent,1.15):root.accent):barButton.chosen||barButton.down?root.tint:barButton.hovered?root.line:"transparent"
   opacity:barButton.primary&&!barButton.enabled?.45:1
   Rectangle{visible:barButton.visualFocus;anchors.fill:parent;anchors.margins:-2;color:"transparent";radius:8;border.width:2;border.color:root.accent}
  }
 }
 component Views:Row{
  spacing:2
  Accessible.role:Accessible.PageTabList;Accessible.name:"View"
  BarButton{text:"Write";chosen:root.mode==="write";onClicked:root.view("write");Accessible.checkable:true;Accessible.checked:chosen}
  BarButton{visible:root.wide;text:"Both";chosen:root.mode==="both";onClicked:root.view("both");Accessible.checkable:true;Accessible.checked:chosen}
  BarButton{text:"Read";chosen:root.mode==="read";onClicked:root.view("read");Accessible.checkable:true;Accessible.checked:chosen}
 }
 component Entry:MenuItem{
  id:entry
  property string note
  implicitHeight:56;leftPadding:20;rightPadding:20
  contentItem:ColumnLayout{
   spacing:0;opacity:entry.enabled?1:.45
   Label{text:entry.text;font.pixelSize:15;color:root.ink;elide:Text.ElideRight;Layout.fillWidth:true}
   Label{text:entry.note;font.pixelSize:13;color:root.soft;elide:Text.ElideRight;Layout.fillWidth:true}
  }
  background:Rectangle{color:entry.highlighted||entry.down?root.tint:"transparent"}
  Accessible.name:text;Accessible.description:note
 }
 component Small:MenuItem{
  id:small
  implicitHeight:visible?44:0;leftPadding:20;rightPadding:20
  contentItem:Label{text:small.text;font.pixelSize:15;color:root.ink;opacity:small.enabled?1:.45;verticalAlignment:Text.AlignVCenter}
  background:Rectangle{color:small.highlighted||small.down?root.tint:"transparent"}
 }
 component Rule:MenuSeparator{topPadding:6;bottomPadding:6;leftPadding:20;rightPadding:20;implicitHeight:visible?13:0;contentItem:Rectangle{implicitHeight:1;color:root.line}}
 Menu{
  id:more;objectName:"moreMenu"
  width:Math.min(300,root.width-16);height:Math.min(implicitHeight,root.height-56);margins:8;topPadding:8;bottomPadding:8
  background:Rectangle{color:root.dark?root.bar:root.canvas;border.color:root.line;radius:12}
  Small{action:undoAction;visible:!root.wide}
  Small{action:redoAction;visible:!root.wide}
  Rule{visible:!root.wide}
  Entry{action:historyAction;note:"Compare, bring back, check who signed"}
  Entry{action:recoverAction;note:"Copies in case something goes wrong"}
  Entry{action:detailsAction;note:"Name, folder and ID"}
  Rule{}
  Entry{action:replaceAction;note:"Keeps the old one as a backup"}
 }
 // The last valid text stays in the preview while a newer one is checked. A refused text has no preview.
 QtObject{
  id:shown;objectName:"previewState"
  property var documentModel:({})
  readonly property string trust:controller.valid?"Preview":documentModel.blocks?"Preview, updating…":controller.error?"No preview. The text needs a correction first.":"Opening…"
  readonly property string error:""
  readonly property int selected:0
  readonly property bool busy:false
  readonly property bool ready:false // Forms stay off in the preview.
  function selectForm(index){}
  function take(){
   if(controller.documentModel.blocks)documentModel=controller.documentModel
   else if(controller.error!==""&&!controller.valid)documentModel={}
  }
  Component.onCompleted:take()
 }
 Connections{target:controller;function onChanged(){shown.take()}}

 padding:0
 background:Rectangle{color:root.canvas}
 ColumnLayout{
  anchors.fill:parent;spacing:0
  Rectangle{
   Layout.fillWidth:true;implicitHeight:bars.implicitHeight+16;color:root.bar
   ColumnLayout{
    id:bars;anchors.fill:parent;anchors.margins:8;anchors.leftMargin:12;spacing:4
    RowLayout{
     objectName:"mainActions";Layout.fillWidth:true;spacing:4
     Image{source:"qrc:/goreemark/com.goreecloud.goreemark.svg";sourceSize:Qt.size(32,32);Layout.preferredWidth:32;Layout.preferredHeight:32;Layout.rightMargin:6;Accessible.ignored:true}
     ColumnLayout{
      spacing:0;Layout.fillWidth:true;Layout.minimumWidth:60
      Label{objectName:"documentName";text:root.shownName;font.pixelSize:16;font.weight:Font.DemiBold;color:root.ink;elide:Text.ElideMiddle;Layout.fillWidth:true;textFormat:Text.PlainText
       Accessible.name:controller.unsavedNew?text:"Editing "+controller.documentPath
       HoverHandler{id:nameHover}
       ToolTip.visible:nameHover.hovered&&root.folder!=="";ToolTip.text:controller.documentPath;ToolTip.delay:500}
      Label{objectName:"documentState";text:(controller.dirty?"Unsaved changes":controller.unsavedNew?"Not saved yet":"All changes saved")+(root.wide&&root.folder!==""?" · "+root.folder:"");font.pixelSize:13;color:root.soft;elide:Text.ElideMiddle;Layout.fillWidth:true;textFormat:Text.PlainText}
     }
     BarButton{visible:root.wide;action:undoAction}
     BarButton{visible:root.wide;action:redoAction}
     Rectangle{visible:root.wide;implicitWidth:1;implicitHeight:24;color:root.line;Layout.leftMargin:4;Layout.rightMargin:4}
     Views{visible:root.wide}
     Rectangle{visible:root.wide;implicitWidth:1;implicitHeight:24;color:root.line;Layout.leftMargin:4;Layout.rightMargin:4}
     BarButton{objectName:"saveButton";action:saveAction;primary:true}
     BarButton{id:moreButton;objectName:"more";text:"More";chosen:more.visible||root.panel!=="";Accessible.name:"More commands";onClicked:more.popup(moreButton,0,moreButton.height)}
    }
    Views{objectName:"narrowViews";visible:!root.wide}
   }
  }
  Rectangle{Layout.fillWidth:true;implicitHeight:1;color:root.line}
  Rectangle{
   visible:controller.replacementUncertain;Layout.fillWidth:true;implicitHeight:uncertain.implicitHeight+20;color:root.tint
   Label{id:uncertain;anchors{left:parent.left;right:parent.right;verticalCenter:parent.verticalCenter;margins:12}
    text:"The last replacement may not have finished. Saving is off for this session. Save a recovery copy, then inspect the source, backup and receipt before you open the document again.";color:root.ink;wrapMode:Text.Wrap;textFormat:Text.PlainText}
  }
  RowLayout{
   Layout.fillWidth:true;Layout.fillHeight:true;spacing:0
   ScrollView{
    objectName:"writing";visible:root.mode!=="read"&&(root.wide||root.panel==="")
    Layout.fillWidth:true;Layout.fillHeight:true;Layout.preferredWidth:1;Layout.preferredHeight:1
    TextArea{
     id:source;objectName:"source";textFormat:TextEdit.PlainText;wrapMode:TextEdit.Wrap
     font.family:"monospace";font.pixelSize:16;selectByMouse:true
     leftPadding:20;rightPadding:20;topPadding:16;bottomPadding:16
     color:root.ink;selectionColor:root.accent;selectedTextColor:root.canvas;background:null
     readOnly:!controller.openedSource||controller.locked
     Accessible.name:"GoreeMark source"
     onTextChanged:if(controller.openedSource)controller.update(text)
     Component.onCompleted:{
      if(controller.openedSource)source.text=controller.source
      // Typing replaces the placeholder title of a new document.
      if(controller.unsavedNew){const at=text.indexOf("Untitled");forceActiveFocus();if(at>=0)select(at,at+8)}
     }
     Connections{target:controller;function onOpened(){source.text=controller.source} function onRestored(text){source.text=text}}
    }
   }
   Rectangle{visible:root.mode==="both";implicitWidth:1;Layout.fillHeight:true;color:root.line}
   DocumentView{
    objectName:"preview";visible:root.mode!=="write"&&(root.wide||root.panel==="")
    Layout.fillWidth:true;Layout.fillHeight:true;Layout.preferredWidth:1;Layout.preferredHeight:1
    controller:shown
    dark:root.dark
   }
   Rectangle{visible:root.wide&&root.panel!=="";implicitWidth:1;Layout.fillHeight:true;color:root.line}
   Item{
    objectName:"panel";visible:root.panel!==""
    Layout.fillHeight:true;Layout.fillWidth:!root.wide;Layout.preferredWidth:root.wide?Math.min(440,root.width*.5):root.width
    VersionsPanel{id:versionsPanel;objectName:"historyDialog";look:root;host:root;controller:root.controller}
    SignedPanel{id:signedPanel;objectName:"signedHistory";look:root;host:root;controller:root.controller}
    ListsPanel{id:listsPanel;objectName:"catalogDialog";look:root;host:root;controller:root.controller}
    MakeListPanel{id:makeListPanel;objectName:"catalogCreate";look:root;host:root;controller:root.controller}
    RecoveryPanel{id:recoveryPanel;objectName:"recoveryPanel";look:root;host:root;controller:root.controller}
    CutShortPanel{id:cutShortPanel;objectName:"transactionDialog";look:root;host:root;controller:root.controller}
    DetailsPanel{id:detailsPanel;objectName:"identityDialog";look:root;host:root;controller:root.controller}
   }
  }
  Rectangle{Layout.fillWidth:true;implicitHeight:1;color:root.line}
  Rectangle{
   Layout.fillWidth:true;implicitHeight:notes.implicitHeight+14;color:controller.error?root.tint:root.bar
   ColumnLayout{
    id:notes;spacing:2
    anchors{left:parent.left;right:parent.right;verticalCenter:parent.verticalCenter;leftMargin:12;rightMargin:12}
    Label{visible:root.panel!=="recovery"&&!controller.automaticEnabled&&controller.automaticNotice!=="";text:controller.automaticNotice;Layout.fillWidth:true;wrapMode:Text.Wrap;textFormat:Text.PlainText;font.pixelSize:14;color:root.soft}
    Label{visible:root.panel!=="recovery"&&controller.recoveryNotice!==""&&controller.recoveryNotice!==controller.status;text:controller.recoveryNotice;Layout.fillWidth:true;wrapMode:Text.Wrap;textFormat:Text.PlainText;font.pixelSize:14;color:root.soft}
    RowLayout{
     Layout.fillWidth:true;spacing:12
     Label{objectName:"status";text:controller.error?"Problem: "+controller.error:controller.status;wrapMode:Text.Wrap;Layout.fillWidth:true;font.pixelSize:14;color:controller.error?root.ink:root.soft;textFormat:Text.PlainText;Accessible.role:Accessible.StatusBar;Accessible.name:text}
     Label{visible:controller.automaticEnabled;text:"Recovery copies are on";font.pixelSize:14;color:root.soft}
     Label{visible:controller.openedSource&&controller.newline==="CRLF";text:"Windows line endings";font.pixelSize:14;color:root.soft}
    }
   }
  }
 }
}
