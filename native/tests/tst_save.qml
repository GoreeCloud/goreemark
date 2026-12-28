import QtQuick
import QtTest
import "../qml"
// Ordinary Save in the real editor window. tools/check_native_save.py prepares each case and reads the files back.
Item{
 id:view;width:1100;height:800
 Component{id:editorWindow;EditorMain{controller:editorController}}
 SignalSpy{id:savedSpy;target:editorController;signalName:"savedNow"}
 TestCase{
  name:"NativeSave";when:windowShown
  property var window:null
  readonly property var c:editorController
  function item(name){const found=findChild(window,name);verify(found!==null,name);return found}
  function idle(){tryVerify(()=>!c.busy&&!c.saveWaiting,15000)}
  function press(name){const b=item(name);tryVerify(()=>b.visible&&b.enabled,5000,name);b.clicked()}
  function pressIn(ask,name){const b=findChild(ask,name);tryVerify(()=>b.visible&&b.enabled,5000,name);b.clicked();tryVerify(()=>!ask.visible)}
  function write(text){const s=item("source");s.insert(s.length,text)}
  function saved(){const n=savedSpy.count;item("save").trigger();tryVerify(()=>savedSpy.count===n+1&&!c.busy,15000,c.status+" "+c.error+" "+c.saveProblem);verify(!c.dirty&&c.valid)}
  function init(){failOnWarning(/.*/)}
  function test_save(){
   tryVerify(()=>c.openedSource&&!c.busy,10000)
   window=createTemporaryObject(editorWindow,view);verify(window!==null);waitForRendering(window.contentItem)
   compare(c.keepEarlier,true)
   this["case_"+GMD_SAVE_CASE.replace("-","_")]()
  }
  function case_plain(){
   const path=c.documentPath,first=c.currentRevision,source=item("source")
   verify(c.valid&&c.saveable);verify(!item("save").enabled);compare(item("save").text,"Save");verify(item("documentState").text.startsWith("All changes saved"))
   // Save right after the last letter, before the check has finished: nothing is lost and nothing is asked.
   write("\nFirst edit\n");verify(!c.valid);verify(item("save").enabled);saved()
   compare(c.documentPath,path);verify(c.currentRevision!==first);verify(c.status.startsWith("Saved. The text from before is kept"));verify(item("documentState").text.startsWith("Saved at "));verify(!item("save").enabled)
   // The page of the icon writes itself again, once, and holds nothing up.
   const mark=item("savedMark");verify(mark.still||mark.playing);tryVerify(()=>!mark.playing,3000);compare(mark.up,1)
   const second=c.currentRevision;write("Second edit\n");tryVerify(()=>c.valid,10000)
   // The cursor and a selection stay where they are, also when the selection was made backwards.
   source.select(30,25);saved();verify(c.currentRevision!==second);compare(source.selectionStart,25);compare(source.selectionEnd,30);compare(source.cursorPosition,25)
   const now=source.text
   // The two texts from before are there, the newest first.
   item("revisionHistory").trigger();tryVerify(()=>c.earlier.length===2&&!c.busy,10000);compare(c.earlier[0].changed,1)
   const rows=item("earlierRows");compare(rows.count,2);rows.itemAt(0).clicked();const page=item("earlierPanel");tryVerify(()=>page.opened&&!!c.earlierText.id&&!c.busy,10000)
   verify(item("earlierSentence").text.endsWith("One line is different from now."),item("earlierSentence").text)
   c.copyEarlier("file://"+copyPath);tryVerify(()=>!c.busy,10000);verify(c.earlierNotice.startsWith("Saved as a new file"),c.earlierNotice)
   // Bringing it back changes only the window, in one step that Undo takes back.
   press("bringBack");tryVerify(()=>source.text===now.replace("Second edit\n",""),2000,source.text);verify(c.dirty);verify(!page.opened)
   tryVerify(()=>c.valid,10000);source.undo();compare(source.text,now);tryVerify(()=>c.valid,10000);verify(!c.dirty)
   // Switched off, the next save keeps nothing more. It stays switched off.
   item("revisionHistory").trigger();idle();press("keepEarlier");verify(!c.keepEarlier)
   write("Third edit\n");saved();compare(c.status,"Saved.");tryVerify(()=>c.earlier.length===2&&!c.busy,10000)
   press("keepEarlier");verify(c.keepEarlier)
   if(GMD_SAVE_DELETE==="1"){
    press("deleteEarlier");const ask=item("deleteEarlierAsk");tryVerify(()=>ask.opened);pressIn(ask,"askNo");idle();compare(c.earlier.length,2)
    press("deleteEarlier");tryVerify(()=>ask.opened);press("confirmDeleteEarlier");tryVerify(()=>c.earlier.length===0&&!c.busy,10000)
   }
   item("historyDialog").close();compare(c.earlier.length,0)
   // A text that is not a document is never saved, and says so.
   source.insert(0,"broken ");item("save").trigger();tryVerify(()=>!c.busy&&c.error!=="",10000);verify(!c.saveWaiting);verify(c.dirty);verify(!item("save").enabled)
  }
  // The engine saved, but its answer was lost. Nothing is called saved until that is certain.
  function case_lost(){
   const before=c.currentRevision;write("\nFirst edit\n");item("save").trigger();idle();tryCompare(c,"saveProblem","unclear",10000)
   verify(c.dirty);compare(c.currentRevision,before);compare(savedSpy.count,0);verify(item("notSaved").visible);verify(item("documentState").text.startsWith("Not saved"))
   press("tryAgain");tryCompare(savedSpy,"count",1,15000);verify(!c.dirty);compare(c.saveProblem,"");verify(!item("notSaved").visible)
  }
  function case_full(){
   write("\nFirst edit\n");item("save").trigger();idle();tryCompare(c,"saveProblem","full",10000)
   verify(item("notSaved").visible);compare(item("notSavedTitle").text,"Not saved: the disk is full");verify(c.valid&&c.dirty);verify(c.status.startsWith("Not saved"))
   // Writing goes on, and the notice stays until a save has worked.
   write("Second edit\n");tryVerify(()=>c.valid,10000);verify(item("notSaved").visible)
   press("tryAgain");tryCompare(savedSpy,"count",1,15000);verify(!item("notSaved").visible);verify(!c.dirty)
  }
  function changed(){
   write("\nFirst edit\n");item("save").trigger();const ask=item("changedAsk");tryVerify(()=>ask.opened,15000);verify(c.dirty&&c.valid);compare(savedSpy.count,0)
   return ask
  }
  function case_changed_replace(){
   let ask=changed();const mine=item("source").text
   // Not now: nothing happens, and the next Save asks again.
   pressIn(ask,"askNo");verify(!c.changedFile.revision);item("save").trigger();tryVerify(()=>ask.opened,15000)
   press("changedCompare");const page=item("otherPanel");tryVerify(()=>page.opened&&!!page.difference.detail&&!c.busy,10000)
   verify(item("otherSentence").text.includes("different"));verify(page.difference.rows.some(r=>r.text==="Other program"));verify(!ask.visible)
   press("otherReplace");tryCompare(savedSpy,"count",1,15000);verify(!page.opened);compare(item("source").text,mine);verify(!c.dirty)
   item("revisionHistory").trigger();tryVerify(()=>c.earlier.length===1&&!c.busy,10000)
  }
  // The other program changes the file once more, after the person has answered.
  function case_changed_twice(){
   const ask=changed();press("changedReplace");tryVerify(()=>!ask.visible);tryVerify(()=>ask.opened&&!c.busy,15000);compare(savedSpy.count,0);verify(c.dirty)
   press("changedReplace");tryCompare(savedSpy,"count",1,15000)
  }
  function case_changed_copy(){
   const ask=changed(),path=c.documentPath;pressIn(ask,"askNo")
   c.saveAs(copyPath);tryCompare(savedSpy,"count",1,15000);compare(c.documentPath,copyPath);verify(!c.dirty&&c.saveable)
   // From here Save updates the copy.
   write("Second edit\n");saved();compare(c.documentPath,copyPath)
  }
  function case_denied(){
   verify(c.valid&&!c.saveable);verify(item("documentState").text.startsWith("Can’t be changed here"));compare(item("save").text,"Save a copy");verify(c.status.startsWith("This file can’t be changed here"))
   write("\nFirst edit\n");tryVerify(()=>c.valid,10000);c.save();verify(!c.busy);compare(savedSpy.count,0);verify(item("save").enabled)
   c.saveAs(copyPath);tryCompare(savedSpy,"count",1,15000);verify(c.saveable);compare(item("save").text,"Save")
  }
  function unfinished(answer){
   const ask=item("unfinishedAsk");tryVerify(()=>ask.opened,5000);verify(!item("source").text.includes("Newer"));verify(c.unfinished.difference.rows.some(r=>r.text==="Newer"))
   pressIn(ask,answer);tryVerify(()=>!c.busy&&c.valid,15000);verify(!c.unfinished.revision);verify(!c.dirty)
  }
  function case_unfinished_newer(){unfinished("useNewer");verify(item("source").text.includes("Newer"));write("After\n");saved()}
  function case_unfinished_file(){unfinished("askNo");verify(!item("source").text.includes("Newer"));item("revisionHistory").trigger();tryVerify(()=>c.earlier.length===1&&!c.busy,10000)}
  function case_closing(){
   // Unchanged: no question.
   const ask=item("closePrompt");write("\nFirst edit\n");tryVerify(()=>c.valid,10000)
   window.close();tryVerify(()=>ask.opened);verify(window.visible);compare(ask.title,"Save before you close?");pressIn(ask,"askNo");verify(window.visible&&c.dirty)
   // The first try fails, so the window stays. The second one works and closes it.
   window.close();tryVerify(()=>ask.opened);press("saveAndClose");tryCompare(c,"saveProblem","full",10000);wait(300);verify(window.visible);verify(c.dirty)
   window.close();tryVerify(()=>ask.opened);press("saveAndClose");tryVerify(()=>!window.visible,15000);verify(!c.dirty);compare(savedSpy.count,1)
  }
 }
}
