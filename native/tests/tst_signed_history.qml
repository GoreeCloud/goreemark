import QtQuick
import QtTest
import "../qml"
Item{
 id:view;width:1100;height:780
 Component{id:editorWindow;EditorMain{controller:editorController}}
 TestCase{
  name:"NativeSignedHistory";when:windowShown
  function local(path){return "file://"+path}
  function settled(text){tryVerify(()=>!editorController.busy&&editorController.historyNotice.includes(text),10000)}
  function test_signed_history(){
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
   let dialog=findChild(window,"historyDialog")
   tryVerify(()=>dialog.visible)
   let details=findChild(dialog,"historyDetails")

   // nothing runs until record, signature and key are all chosen; cancel clears them
   findChild(dialog,"verifySignedRevision").clicked()
   let ask=findChild(window,"signedRevision")
   let confirm=findChild(ask,"confirmSignedRevision")
   tryVerify(()=>ask.visible)
   verify(!confirm.enabled)
   ask.record=local(GMD_SIGNED_RECORD);verify(!confirm.enabled)
   ask.signature=local(GMD_SIGNATURE);verify(!confirm.enabled)
   ask.trustedKey=local(GMD_TRUSTED_KEY);verify(confirm.enabled)
   ask.reject();tryVerify(()=>!ask.visible)
   compare(ask.trustedKey.toString(),"");verify(!editorController.busy&&!editorController.history.revision)

   findChild(dialog,"verifySignedRevision").clicked();tryVerify(()=>ask.visible)
   ask.record=local(GMD_SIGNED_RECORD);ask.signature=local(GMD_SIGNATURE);ask.trustedKey=local(GMD_TRUSTED_KEY)
   confirm.clicked()
   settled("signature matches the key you chose")
   verify(editorController.history.signature_verified)
   verify(details.text.includes("Signature: verified · signer SHA256:"))
   let revision=editorController.history.revision

   // an ordinary inspection of the same record must not inherit the verified state
   editorController.inspectRevision(local(GMD_SIGNED_RECORD))
   settled("is not checked")
   compare(editorController.history.revision,revision)
   verify(!editorController.history.signature_verified&&details.text.includes("Signature: not checked"))

   // wrong key, wrong record, wrong file type and an unsigned engine reply all clear the panel
   for(let args of [[GMD_SIGNED_RECORD,GMD_SIGNATURE,GMD_WRONG_KEY],[GMD_SIGNED_OTHER,GMD_SIGNATURE,GMD_TRUSTED_KEY],[GMD_SIGNED_RECORD,GMD_TRUSTED_KEY,GMD_TRUSTED_KEY],[GMD_SIGNED_RECORD,GMD_CONFUSED_SIGNATURE,GMD_TRUSTED_KEY]]){
    editorController.inspectSignedRevision(local(args[0]),local(args[1]),local(args[2]))
    settled("not confirmed")
    verify(!editorController.history.revision&&!editorController.history.signature_verified)
   }
   editorController.inspectSignedRevision(local(GMD_SIGNATURE),local(GMD_SIGNATURE),local(GMD_TRUSTED_KEY))
   verify(!editorController.busy&&editorController.historyNotice.startsWith("Choose"))
   editorController.inspectSignedRevision(local(GMD_SIGNED_RECORD),local(GMD_SIGNATURE),"https://example.invalid/key.pub")
   verify(!editorController.busy&&!editorController.history.revision)

   window.width=360;window.height=640
   findChild(dialog,"verifySignedRevision").clicked();tryVerify(()=>ask.opened)
   tryVerify(()=>ask.width<=window.width-24&&ask.height<=window.height-24)
   ask.close();tryVerify(()=>!ask.visible)
   dialog.close();tryVerify(()=>!dialog.visible)
   compare(source.text,draft);verify(editorController.dirty);verify(editorController.valid)
  }
 }
}
