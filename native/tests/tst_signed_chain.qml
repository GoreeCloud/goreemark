import QtQuick
import QtTest
import "../qml"
Item{
 id:view;width:1100;height:800
 Component{id:editorWindow;EditorMain{controller:editorController}}
 TestCase{
  name:"NativeSignedChain";when:windowShown
  function entry(i,key,signature){let r="file://"+GMD_CHAIN+"/r"+i+".gmdrev";return {record:r,signature:signature?"file://"+signature:r+".sig",key:"file://"+(key||(i===2?GMD_OTHER_KEY:GMD_TRUSTED_KEY))}}
  function settled(text){tryVerify(()=>!editorController.busy&&editorController.historyNotice.includes(text),10000)}
  function test_signed_chain(){
   failOnWarning(/.*/)
   tryVerify(()=>editorController.valid,10000)
   let window=createTemporaryObject(editorWindow,view)
   verify(window!==null)
   let source=findChild(window,"source")
   source.insert(source.length,"\nunsaved text")
   tryVerify(()=>editorController.valid,10000)
   let draft=source.text
   findChild(window,"revisionHistory").trigger()
   // The buttons are off until the list of earlier texts is there.
   tryVerify(()=>!editorController.busy,10000)
   let panel=findChild(window,"historyDialog");tryVerify(()=>panel.visible)
   findChild(panel,"verifySignedHistory").clicked()
   let dialog=findChild(window,"signedHistory");tryVerify(()=>dialog.opened)
   let add=findChild(dialog,"addSignedRevision"),remove=findChild(dialog,"removeSignedRevision"),confirm=findChild(dialog,"confirmSignedHistory"),rows=findChild(dialog,"signedHistoryRows")
   verify(!add.enabled&&!remove.enabled&&!confirm.enabled)
   function append(i){
    let e=entry(i);dialog.record=e.record;verify(!add.enabled);dialog.signature=e.signature;dialog.key=e.key;verify(add.enabled);add.clicked()
    compare(dialog.record.toString(),"");compare(dialog.signature.toString(),"");compare(dialog.key.toString(),e.key);verify(!add.enabled)
   }
   append(1);append(2);append(3)
   compare(dialog.items.length,3)
   confirm.clicked();settled("Every version matches its signature")
   tryVerify(()=>rows.count===3&&rows.itemAt(2)!==null)
   let entries=editorController.signedChain.entries
   compare(entries[1].parent,entries[0].revision);compare(entries[2].parent,entries[1].revision)
   compare(entries[0].signer,entries[2].signer);verify(entries[0].signer!==entries[1].signer)
   verify(rows.itemAt(1).text.includes("Verified 2 · signer "+entries[1].signer))

   // editing the list withdraws the verified result until it is checked again
   remove.clicked();compare(dialog.items.length,2);compare(rows.count,0);compare(editorController.historyNotice,"")
   confirm.clicked();settled("Every version matches its signature");tryVerify(()=>rows.count===2)

   // order, gap, wrong key and a reply covering too few records all clear the result
   for(let list of [[entry(2),entry(1)],[entry(1),entry(3)],[entry(1),entry(2,GMD_TRUSTED_KEY)],[entry(1),entry(1)],[entry(1),entry(2,"",GMD_CONFUSED_SIGNATURE)]]){
    editorController.verifySignedHistory(list);settled("not confirmed")
    verify(!editorController.signedChain.entries);compare(rows.count,0)
   }
   // refused before the engine runs
   let many=[];for(let i=0;i<33;++i)many.push(entry(1))
   for(let list of [[],many,[entry(1),{record:"https://example.invalid/r.gmdrev",signature:"",key:""}],[{}]]){
    editorController.verifySignedHistory(list)
    verify(!editorController.busy&&editorController.historyNotice.startsWith("Choose")&&!editorController.signedChain.entries)
   }
   // a later single inspection must not leave an old verified history behind
   editorController.verifySignedHistory([entry(1),entry(2)]);settled("Every version matches its signature")
   editorController.inspectRevision(entry(1).record);settled("is not checked")
   verify(!editorController.signedChain.entries)

   window.width=360;window.height=640
   let actions=findChild(dialog,"chainActions")
   tryVerify(()=>dialog.width<=window.width&&actions.width>0&&actions.width<=dialog.width)
   for(let i=0;i<actions.children.length;++i){let b=actions.children[i];tryVerify(()=>b.x+b.width<=actions.width+0.5)}
   dialog.close();tryVerify(()=>!dialog.visible)
   compare(dialog.items.length,0);compare(dialog.key.toString(),"");verify(!editorController.signedChain.entries&&!editorController.history.revision)
   panel.close();tryVerify(()=>!panel.visible)
   compare(source.text,draft);verify(editorController.dirty);verify(editorController.valid)
  }
 }
}
