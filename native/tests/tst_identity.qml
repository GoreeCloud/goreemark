import QtQuick
import QtTest
import "../qml"
Item{
 id:view;width:1100;height:800
 Component{id:editorWindow;EditorMain{controller:editorController}}
 TestCase{
  name:"NativeDocumentIdentity";when:windowShown
  function local(name){return "file://"+GMD_ID_DIRECTORY+"/"+name}
  function settled(text){tryVerify(()=>!editorController.busy&&editorController.identityNotice.includes(text),10000)}
  function test_identity(){
   failOnWarning(/.*/)
   tryVerify(()=>editorController.valid,10000)
   let window=createTemporaryObject(editorWindow,view)
   verify(window!==null)
   let source=findChild(window,"source"),text=source.text,path=editorController.documentPath,revision=editorController.currentRevision
   let id=editorController.documentId,named=id!==""
   let dialog=findChild(window,"identityDialog"),confirm=findChild(dialog,"confirmIdentity")
   findChild(window,"documentIdentity").trigger()
   tryVerify(()=>dialog.opened)
   compare(findChild(dialog,"currentIdentity").text,"Current ID: "+(named?id:"none"))
   compare(findChild(dialog,"assignIdentity").visible,!named)
   compare(findChild(dialog,"renewIdentity").visible,named)
   compare(findChild(dialog,"removeIdentity").visible,named)
   verify(!confirm.enabled)

   // changes that do not apply, the open file and remote files are refused before the engine runs
   for(let args of [[local("no.gmd"),named?"assign":"renew"],[local("no.gmd"),named?"":"remove"],["file://"+path,named?"renew":"assign"],[local("no.txt"),named?"renew":"assign"],["https://example.invalid/no.gmd",named?"renew":"assign"]]){
    editorController.saveIdentityCopy(args[0],args[1])
    verify(!editorController.busy&&editorController.identityNotice.startsWith("Choose"))
   }
   // the new copy is saved and the open document stays bound, valid and clean
   function unchanged(){compare(editorController.documentPath,path);compare(editorController.currentRevision,revision);compare(editorController.documentId,id);compare(source.text,text);verify(editorController.valid&&!editorController.dirty)}
   for(let step of named?[["renewIdentity","renewed.gmd","New copy saved with ID "],["removeIdentity","removed.gmd","without a document ID"]]:[["assignIdentity","assigned.gmd","New copy saved with ID "]]){
    if(named){let choice=findChild(dialog,step[0]);mouseClick(choice);tryVerify(()=>choice.checked);compare(dialog.change,step[0].replace("Identity",""))}else compare(dialog.change,"assign")
    dialog.destination=local(step[1]);verify(confirm.enabled)
    confirm.clicked();settled(step[2]);unchanged()
    verify(!named||!editorController.identityNotice.includes(id))
    confirm.clicked();settled("not confirmed");unchanged()
   }
   dialog.close();tryVerify(()=>!dialog.visible)
   compare(dialog.destination.toString(),"");compare(editorController.identityNotice,"")

   // unsaved changes block the operation and are kept
   source.insert(source.length,"\nunsaved text")
   tryVerify(()=>editorController.valid&&editorController.dirty,10000)
   let draft=source.text
   findChild(window,"documentIdentity").trigger();tryVerify(()=>dialog.opened)
   if(named){verify(findChild(dialog,"renewIdentity").checked&&!findChild(dialog,"removeIdentity").checked);compare(dialog.change,"renew")}
   dialog.destination=local("no.gmd");verify(!confirm.enabled)
   editorController.saveIdentityCopy(local("no.gmd"),named?"renew":"assign")
   verify(!editorController.busy&&editorController.identityNotice.startsWith("Save your changes first"))
   window.width=360;window.height=640
   tryVerify(()=>dialog.width<=window.width-24&&dialog.height<=window.height-24)
   dialog.close();tryVerify(()=>!dialog.visible)
   let actions=findChild(window,"mainActions")
   tryVerify(()=>actions.width>0&&actions.width<=window.width)
   for(let i=0;i<actions.children.length;++i){let b=actions.children[i];if(b.visible)tryVerify(()=>b.x+b.width<=actions.width+0.5)}
   compare(source.text,draft);verify(editorController.dirty&&editorController.valid)
  }
 }
}
