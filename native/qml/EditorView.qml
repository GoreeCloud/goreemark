import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Dialogs
Pane{
 id:root
 required property var controller
 // A check of the text and the list beside it never hold a panel up.
 readonly property bool busy:controller.locked
 // One panel at a time stands beside the text. "" means none.
 property string panel:""
 readonly property var pages:({versions:versionsPanel,earlier:earlierPanel,other:otherPanel,signed:signedPanel,lists:listsPanel,makeList:makeListPanel,recovery:recoveryPanel,cutShort:cutShortPanel,details:detailsPanel})
 function show(name){
  if(busy||!pages[name])return
  if(panel!==""&&pages[name].cameFrom!==panel)closePanel()
  panel=name;pages[name].shown()
 }
 function leave(name){
  if(busy||panel!==name)return
  panel=pages[name].cameFrom;pages[name].closed()
  if(panel==="")source.forceActiveFocus()
 }
 function closePanel(){while(panel!==""&&!busy)leave(panel)}
 function fileName(place){const last=place.toString().replace(/\/+$/,"").split("/").pop();if(!place.toString().startsWith("file:"))return last;try{return decodeURIComponent(last)}catch(e){return last}}
 function title(place){return fileName(place).replace(/(\.gmdrev|\.gmdcat|\.gmdrecover)?(\.age)?$/,"").replace(/\.(gmd|gmdtxn)$/,"")}
 signal nameRefused()
 SaveDialog{id:destination;title:controller.unsavedNew?"Save the document":"Save a copy";onRejected:root.nameRefused();nameFilters:["GoreeMark (*.gmd)"];defaultSuffix:"gmd";onAccepted:controller.saveUrl(chosenFile)}
 // Times are shown the way this computer writes them.
 function clock(ms){return new Date(ms).toLocaleTimeString(Qt.locale(),Locale.ShortFormat)}
 function daysAgo(ms){const day=d=>new Date(d.getFullYear(),d.getMonth(),d.getDate()).getTime();return Math.round((day(new Date())-day(new Date(ms)))/86400000)}
 function date(ms){const at=new Date(ms);return at.toLocaleDateString(Qt.locale(),at.getFullYear()===new Date().getFullYear()?"MMMM d":"MMMM d, yyyy")}
 function when(ms){const days=daysAgo(ms);return (days===0?"Today":days===1?"Yesterday":date(ms))+", "+clock(ms)}
 // Inside a sentence: "at 4:39 PM", "yesterday at 9:30 PM", "on December 24 at 5:15 PM".
 function at(ms){const days=daysAgo(ms);return (days===0?"":days===1?"yesterday ":"on "+date(ms)+" ")+"at "+clock(ms)}
 function textFrom(ms){const days=daysAgo(ms);return "the text from "+(days===0?"":days===1?"yesterday, ":date(ms)+", ")+clock(ms)}
 function changedLines(d){
  const rows=d.rows||[],count=kind=>rows.filter(r=>r.kind===kind).length
  return d.detail==="complete"?Math.max(count("added"),count("removed")):Math.max(d.left_changed_lines||0,d.right_changed_lines||0)
 }
 // One Save for every document. A new one, or one that can't be changed here, needs a name first.
 readonly property bool inPlace:!controller.unsavedNew&&controller.saveable
 function save(){if(inPlace)controller.save();else saveCopy()}
 function saveCopy(){if(controller.valid)destination.open()}
 readonly property var refusals:({
  full:"the disk is full",denied:"you may not change this folder","read-only":"the file or its disk can’t be written to",missing:"the file or its folder isn’t there any more",
  store:"the text from before can’t be kept",busy:"another window is saving this file",unclear:"no clear answer came back",
  unsupported:"this folder can’t swap two files safely",rights:"the file’s own permissions can’t be kept",link:"this is a link to another file",names:"this file has more than one name",owner:"this file belongs to someone else",special:"this file can’t be changed safely"})
 // Trying again helps with some of them only.
 readonly property bool again:!["unsupported","rights","link","names","owner","special"].includes(controller.saveProblem)
 Connections{
  target:controller
  function onChanged(){root.askWhatIsNeeded()}
  function onSavedNow(){mark.play();root.leave("other")}
 }
 Component.onCompleted:askWhatIsNeeded()
 function askWhatIsNeeded(){
  if(busy)return
  if(controller.unfinished.revision&&!unfinishedAsk.visible)unfinishedAsk.open()
  const now=controller.changedFile
  if(!now.revision)return
  // Changed once more while the person was looking at it: show the newest one.
  if(panel==="other"){if(!now.difference&&!now.failed&&!controller.busy)controller.compareWithFile()}
  else if(!changedAsk.visible)changedAsk.open()
 }
 Ask{
  id:changedAsk;objectName:"changedAsk";property bool looking:false
  look:root;wide:520;title:"Another program changed this file";no:"Not now";asks:false
  Words{look:root;soft:true;text:"“"+root.fileName(controller.documentPath)+"” was changed"+(controller.changedFile.modified>0?" "+root.at(controller.changedFile.modified):"")+", while you were writing. Your text isn’t saved yet, and nothing is lost."}
  Rectangle{Layout.fillWidth:true;Layout.topMargin:12;implicitHeight:1;color:root.line}
  NextRow{objectName:"changedCopy";look:root;text:"Save mine as a copy";note:"Both texts stay. You go on in the copy.";onClicked:{changedAsk.close();root.saveCopy()}}
  NextRow{objectName:"changedReplace";look:root;text:"Put mine in this file";note:"The other text is kept under Saved versions.";onClicked:{changedAsk.looking=true;changedAsk.close();controller.saveOverOther()}}
  NextRow{objectName:"changedCompare";look:root;last:true;text:"See what is different";note:"Nothing is saved yet.";onClicked:{changedAsk.looking=true;changedAsk.close();root.show("other")}}
  onAboutToShow:looking=false
  onClosed:if(!looking)controller.clearChangedFile()
 }
 Ask{
  id:unfinishedAsk;objectName:"unfinishedAsk"
  readonly property var stopped:controller.unfinished
  look:root;wide:520;title:"Your last save didn’t finish";no:"Keep the file as it is";yes:"Use the newer text";yesName:"useNewer";closePolicy:Popup.NoAutoClose
  Words{look:root;soft:true;text:"Something stopped it "+root.at(unfinishedAsk.stopped.started||0)+", such as a power cut. Nothing is lost: both texts are complete."}
  Rectangle{Layout.fillWidth:true;Layout.topMargin:12;implicitHeight:1;color:root.line}
  Fact{look:root;label:"In the file";value:root.textFrom(controller.fileModified).replace("the","The")}
  Fact{look:root;label:"Newer text";value:root.textFrom(unfinishedAsk.stopped.started||0).replace("the","The")}
  DiffRows{look:root;rows:unfinishedAsk.stopped.difference?unfinishedAsk.stopped.difference.rows:[];first:"the file";second:"the newer text";Layout.topMargin:14}
  Words{look:root;soft:true;Layout.topMargin:12;text:"The one you don’t use stays under Saved versions."}
  onAccepted:controller.finishUnfinished(true)
  onRejected:controller.finishUnfinished(false)
 }
 // Commands. The toolbar and the menu share them, so both are always on or off together.
 readonly property bool open:controller.openedSource&&!controller.busy
 Action{id:undoAction;objectName:"undo";text:"Undo";enabled:source.canUndo&&!controller.locked;onTriggered:source.undo()}
 Action{id:redoAction;objectName:"redo";text:"Redo";enabled:source.canRedo&&!controller.locked;onTriggered:source.redo()}
 Action{id:saveAction;objectName:"save";text:controller.unsavedNew||controller.saveable||!controller.openedSource?"Save":"Save a copy";shortcut:StandardKey.Save;enabled:root.inPlace?controller.canSave:controller.valid;onTriggered:root.save()}
 Action{id:copyAction;objectName:"saveCopy";text:"Save a copy";shortcut:StandardKey.SaveAs;enabled:!controller.unsavedNew&&controller.valid;onTriggered:root.saveCopy()}
 Action{id:historyAction;objectName:"revisionHistory";text:"Saved versions";enabled:root.open;onTriggered:root.show("versions")}
 Action{id:recoverAction;objectName:"recovery";text:"Recovery";enabled:root.open;onTriggered:root.show("recovery")}
 Action{id:detailsAction;objectName:"documentIdentity";text:"Document details";enabled:root.open;onTriggered:root.show("details")}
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
 // Larger text, as the desktop asks for it. A very small window has no room for the largest bars and
 // buttons, so there they grow less. Headings grow by the same step as the text, not by the same share.
 property real textSize:1
 readonly property real zoom:Math.max(1,Math.min(textSize,width/213,height/280))
 function px(n){return Math.round(n<=16?n*zoom:n+16*(zoom-1))}
 // A height that was made for a number of lines of usual text.
 function tall(n,lines){return Math.round(n+18*(lines||1)*(zoom-1))}
 readonly property bool wide:width>=720*zoom
 // No room for the name and the buttons in one line.
 readonly property bool tight:width<320*zoom
 // How wide a page beside the text is, without its margins, and whether it has room for two things in a line.
 readonly property real room:(wide?Math.min(440*zoom,width*.5):width)-48
 readonly property bool roomy:room>=272*zoom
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
  implicitHeight:root.tall(40);leftPadding:14;rightPadding:14;font.pixelSize:root.px(15)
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
  implicitHeight:Math.max(root.tall(56,2),root.zoom>1?contentItem.implicitHeight+16:0);leftPadding:20;rightPadding:20
  contentItem:ColumnLayout{
   spacing:0;opacity:entry.enabled?1:.45
   Label{text:entry.text;font.pixelSize:root.px(15);color:root.ink;wrapMode:root.zoom>1?Text.Wrap:Text.NoWrap;elide:root.zoom>1?Text.ElideNone:Text.ElideRight;Layout.fillWidth:true}
   Label{text:entry.note;font.pixelSize:root.px(13);color:root.soft;wrapMode:root.zoom>1?Text.Wrap:Text.NoWrap;elide:root.zoom>1?Text.ElideNone:Text.ElideRight;Layout.fillWidth:true}
  }
  background:Rectangle{color:entry.highlighted||entry.down?root.tint:"transparent"}
  Accessible.name:text;Accessible.description:note
 }
 component Small:MenuItem{
  id:small
  implicitHeight:visible?root.tall(44):0;leftPadding:20;rightPadding:20
  contentItem:Label{text:small.text;font.pixelSize:root.px(15);color:root.ink;opacity:small.enabled?1:.45;verticalAlignment:Text.AlignVCenter}
  background:Rectangle{color:small.highlighted||small.down?root.tint:"transparent"}
 }
 component Rule:MenuSeparator{topPadding:6;bottomPadding:6;leftPadding:20;rightPadding:20;implicitHeight:visible?13:0;contentItem:Rectangle{implicitHeight:1;color:root.line}}
 Menu{
  id:more;objectName:"moreMenu"
  width:Math.min(300*root.zoom,root.width-16);height:Math.min(implicitHeight,root.height-56);margins:8;topPadding:8;bottomPadding:8
  background:Rectangle{color:root.dark?root.bar:root.canvas;border.color:root.line;radius:12}
  Small{action:undoAction;visible:!root.wide}
  Small{action:redoAction;visible:!root.wide}
  Rule{visible:!root.wide}
  Entry{action:copyAction;note:"As a new file. You go on in the copy"}
  Rule{}
  Entry{action:historyAction;note:"Compare, bring back, check who signed"}
  Entry{action:recoverAction;note:"Copies in case something goes wrong"}
  Entry{action:detailsAction;note:"Name, folder and ID"}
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
    GridLayout{
     objectName:"mainActions";Layout.fillWidth:true;columns:root.tight?1:2;columnSpacing:4;rowSpacing:4
     RowLayout{
      spacing:4;Layout.fillWidth:true;Layout.fillHeight:true;Layout.maximumHeight:Infinity
      SavedMark{id:mark;objectName:"savedMark";Layout.rightMargin:6;Accessible.ignored:true}
      ColumnLayout{
       spacing:0;Layout.fillWidth:true;Layout.minimumWidth:60
       Label{objectName:"documentName";text:root.shownName;font.pixelSize:root.px(16);font.weight:Font.DemiBold;color:root.ink;elide:Text.ElideMiddle;Layout.fillWidth:true;textFormat:Text.PlainText
        Accessible.name:controller.unsavedNew?text:"Editing "+controller.documentPath
        HoverHandler{id:nameHover}
        ToolTip.visible:nameHover.hovered&&root.folder!=="";ToolTip.text:controller.documentPath;ToolTip.delay:500}
       Label{objectName:"documentState";text:(controller.saveProblem!==""&&controller.dirty?"Not saved":controller.openedSource&&!controller.unsavedNew&&!controller.saveable?"Can’t be changed here":controller.dirty?"Unsaved changes":controller.unsavedNew?"Not saved yet":controller.savedAt>0?"Saved at "+root.clock(controller.savedAt):"All changes saved")+(root.wide&&root.folder!==""?" · "+root.folder:"");font.pixelSize:root.px(13);color:root.soft;elide:Text.ElideMiddle;Layout.fillWidth:true;textFormat:Text.PlainText}
      }
     }
     RowLayout{
      spacing:4;Layout.fillWidth:false
      BarButton{visible:root.wide;action:undoAction}
      BarButton{visible:root.wide;action:redoAction}
      Rectangle{visible:root.wide;implicitWidth:1;implicitHeight:24*root.zoom;color:root.line;Layout.leftMargin:4;Layout.rightMargin:4}
      Views{visible:root.wide}
      Rectangle{visible:root.wide;implicitWidth:1;implicitHeight:24*root.zoom;color:root.line;Layout.leftMargin:4;Layout.rightMargin:4}
      BarButton{objectName:"saveButton";action:saveAction;primary:true}
      BarButton{id:moreButton;objectName:"more";text:"More";chosen:more.visible||root.panel!=="";Accessible.name:"More commands";onClicked:more.popup(moreButton,0,moreButton.height)}
     }
    }
    Views{objectName:"narrowViews";visible:!root.wide}
   }
  }
  Rectangle{Layout.fillWidth:true;implicitHeight:1;color:root.line}
  Rectangle{
   objectName:"notSaved";visible:controller.saveProblem!==""&&controller.dirty;Layout.fillWidth:true;implicitHeight:root.zoom>1?Math.min(refused.implicitHeight+28,Math.max(root.height*.27,Math.min(root.height*.5,root.height-330))):refused.implicitHeight+28;color:root.tint
   ScrollView{
    id:refusal;anchors.fill:parent;clip:true;contentWidth:availableWidth;contentHeight:refused.implicitHeight+28
    Item{
     width:refusal.availableWidth;implicitHeight:refused.implicitHeight+28
     GridLayout{
      id:refused;columns:root.wide?3:1;columnSpacing:16;rowSpacing:12
      anchors{left:parent.left;right:parent.right;top:parent.top;leftMargin:20;rightMargin:20;topMargin:14}
      Mark{zoom:root.zoom;visible:root.wide;ink:root.accent;kind:"problem"}
      ColumnLayout{
       spacing:2;Layout.fillWidth:true
       Words{objectName:"notSavedTitle";look:root;strong:true;text:"Not saved: "+(root.refusals[controller.saveProblem]||"something went wrong");Accessible.role:Accessible.AlertMessage}
       Words{look:root;text:controller.saveProblem==="unclear"?"Your text is in this window. Trying again is safe: it never saves twice.":controller.saveProblem==="missing"?"Your text is only in this window.":(controller.fileModified>0?"The file still has "+root.textFrom(controller.fileModified)+". ":"The file is unchanged. ")+"Your new text is only in this window."+(controller.saveProblem==="store"?" You can switch off “Before your last saves” under Saved versions.":"")}
      }
      Choices{
       id:nextTry;room:root.wide?1000:root.width-40;Layout.fillWidth:stacked
       Press{objectName:"tryAgain";visible:root.again;look:root;text:"Try again";enabled:controller.canSave;Layout.fillWidth:nextTry.stacked;onClicked:controller.save()}
       Press{objectName:"saveElsewhere";look:root;quiet:root.again;ground:root.canvas;text:root.again?"Save somewhere else":"Save a copy";enabled:controller.valid;Layout.fillWidth:nextTry.stacked;onClicked:root.saveCopy()}
      }
     }
    }
   }
  }
  Rectangle{visible:controller.saveProblem!==""&&controller.dirty;Layout.fillWidth:true;implicitHeight:1;color:root.line}
  RowLayout{
   Layout.fillWidth:true;Layout.fillHeight:true;spacing:0
   ScrollView{
    objectName:"writing";visible:root.mode!=="read"&&(root.wide||root.panel==="")
    Layout.fillWidth:true;Layout.fillHeight:true;Layout.preferredWidth:1;Layout.preferredHeight:1
    TextArea{
     id:source;objectName:"source";textFormat:TextEdit.PlainText;wrapMode:TextEdit.Wrap
     font.family:"monospace";font.pixelSize:Math.round(16*root.textSize);selectByMouse:true
     leftPadding:20;rightPadding:20;topPadding:16;bottomPadding:16
     color:root.ink;selectionColor:root.accent;selectedTextColor:root.canvas;background:null
     // Qt moves the cursor to the end each time a text area is locked or unlocked. It goes back here.
     readonly property bool held:!controller.openedSource||controller.locked
     readOnly:true
     function hold(){
      const at=cursorPosition,from=selectionStart,to=selectionEnd;readOnly=held
      if(from===to)cursorPosition=at;else if(at===from)select(to,from);else select(from,to)
     }
     onHeldChanged:hold()
     Accessible.name:"GoreeMark source"
     onTextChanged:if(controller.openedSource)controller.update(text)
     Component.onCompleted:{
      readOnly=held
      if(controller.openedSource)source.text=controller.source
      // Typing replaces the placeholder title of a new document.
      if(controller.unsavedNew){const at=text.indexOf("Untitled");forceActiveFocus();if(at>=0)select(at,at+8)}
     }
     Connections{target:controller;function onOpened(){source.text=controller.source} function onRestored(text){source.text=text}
      // One step, so that Undo takes it back.
      function onBroughtBack(text){source.selectAll();source.cursorSelection.text=text;source.cursorPosition=0}}
    }
   }
   Rectangle{visible:root.mode==="both";implicitWidth:1;Layout.fillHeight:true;color:root.line}
   DocumentView{
    id:preview;objectName:"preview";visible:root.mode!=="write"&&(root.wide||root.panel==="")
    Layout.fillWidth:true;Layout.fillHeight:true;Layout.preferredWidth:1;Layout.preferredHeight:1
    controller:shown
    dark:root.dark;textSize:root.textSize
    // Over the page and not in its layout. It takes no clicks and goes away with the first letter.
    NewPage{
     objectName:"newPage";parent:preview;anchors.fill:parent;look:root;dark:root.dark
     visible:controller.unsavedNew&&!controller.dirty&&!!shown.documentModel.blocks
    }
   }
   Rectangle{visible:root.wide&&root.panel!=="";implicitWidth:1;Layout.fillHeight:true;color:root.line}
   Item{
    objectName:"panel";visible:root.panel!==""
    Layout.fillHeight:true;Layout.fillWidth:!root.wide;Layout.preferredWidth:root.wide?root.room+48:root.width
    VersionsPanel{id:versionsPanel;objectName:"historyDialog";look:root;host:root;controller:root.controller;earlierPage:earlierPanel}
    EarlierPanel{id:earlierPanel;objectName:"earlierPanel";look:root;host:root;controller:root.controller}
    OtherTextPanel{id:otherPanel;objectName:"otherPanel";look:root;host:root;controller:root.controller}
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
    Label{visible:root.panel!=="recovery"&&!controller.automaticEnabled&&controller.automaticNotice!=="";text:controller.automaticNotice;Layout.fillWidth:true;wrapMode:Text.Wrap;textFormat:Text.PlainText;font.pixelSize:root.px(14);color:root.soft}
    Label{visible:root.panel!=="recovery"&&controller.recoveryNotice!==""&&controller.recoveryNotice!==controller.status;text:controller.recoveryNotice;Layout.fillWidth:true;wrapMode:Text.Wrap;textFormat:Text.PlainText;font.pixelSize:root.px(14);color:root.soft}
    GridLayout{
     Layout.fillWidth:true;columns:root.zoom===1||root.wide?3:1;columnSpacing:12;rowSpacing:2
     Label{objectName:"status";text:controller.error?"Problem: "+controller.error:controller.status;wrapMode:Text.Wrap;Layout.fillWidth:true;font.pixelSize:root.px(14);color:controller.error?root.ink:root.soft;textFormat:Text.PlainText;Accessible.role:Accessible.StatusBar;Accessible.name:text}
     Label{visible:controller.automaticEnabled;text:"Recovery copies are on";font.pixelSize:root.px(14);color:root.soft}
     Label{visible:controller.openedSource&&controller.newline==="CRLF";text:"Windows line endings";font.pixelSize:root.px(14);color:root.soft}
    }
   }
  }
 }
}
