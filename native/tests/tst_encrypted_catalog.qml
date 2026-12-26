import QtQuick
import QtTest
import "../qml"
Item{
 id:view;width:1100;height:800
 Component{id:editorWindow;EditorMain{controller:editorController}}
 TestCase{
  name:"NativeEncryptedRevisionCatalog";when:windowShown
  function local(path){return "file://"+path}
  function settled(text){tryVerify(()=>!editorController.busy&&editorController.catalogNotice.includes(text),10000)}
  function test_encrypted_catalog(){
   failOnWarning(/.*/)
   tryVerify(()=>editorController.valid,10000)
   let window=createTemporaryObject(editorWindow,view)
   verify(window!==null)
   let source=findChild(window,"source")
   source.insert(source.length,"\nUnsaved text\n")
   tryVerify(()=>editorController.valid,10000)
   let draft=source.text
   findChild(window,"revisionCatalogs").clicked()
   let dialog=findChild(window,"catalogDialog")
   tryVerify(()=>dialog.visible)
   let plainVerify=findChild(dialog,"verifyCatalog")
   let sealedVerify=findChild(dialog,"verifyEncryptedCatalog")
   verify(!plainVerify.enabled&&!sealedVerify.visible&&!sealedVerify.enabled)

   // creation stays disabled until every explicit input is present; cancel clears all of them
   let create=findChild(window,"catalogCreate")
   let confirm=findChild(create,"confirmCatalogCreate")
   let recipient=findChild(create,"catalogRecipient")
   findChild(dialog,"createCatalog").clicked()
   tryVerify(()=>create.visible)
   verify(!confirm.enabled)
   create.records=[local(GMD_ECAT_Z),local(GMD_ECAT_A)];verify(!confirm.enabled)
   create.destination=local(GMD_ECAT_NEW);verify(!confirm.enabled)
   create.recordIdentity=local(GMD_ECAT_RECORD_KEY);verify(!confirm.enabled)
   recipient.text=GMD_ECAT_RECIPIENT;verify(confirm.enabled)
   create.close();tryVerify(()=>!create.visible)
   compare(create.records.length,0);compare(create.recordIdentity.toString(),"");compare(create.destination.toString(),"");compare(recipient.text,"")
   verify(!editorController.busy);compare(editorController.catalogNotice,"")

   findChild(dialog,"createCatalog").clicked()
   tryVerify(()=>create.visible)
   create.records=[local(GMD_ECAT_Z),local(GMD_ECAT_A)]
   create.destination=local(GMD_ECAT_NEW);create.recordIdentity=local(GMD_ECAT_RECORD_KEY);recipient.text=GMD_ECAT_RECIPIENT
   confirm.clicked()
   settled("Locked list saved")
   tryVerify(()=>!create.visible)
   compare(create.recordIdentity.toString(),"")
   verify(!editorController.catalog.catalog_sha256&&!sealedVerify.enabled)

   // inspection requires the catalog identity and never opens listed records
   let keys=findChild(window,"catalogKeys")
   let decrypt=findChild(keys,"confirmCatalogKeys")
   keys.mode="inspect";keys.record=local(GMD_ECAT_NEW);keys.open()
   tryVerify(()=>keys.visible)
   verify(!decrypt.enabled)
   keys.catalogIdentity=local(GMD_ECAT_KEY);verify(decrypt.enabled)
   decrypt.clicked()
   settled("List opened")
   tryVerify(()=>!keys.visible)
   compare(keys.catalogIdentity.toString(),"");compare(keys.record.toString(),"")
   verify(editorController.catalog.encrypted&&!editorController.catalogVerified)
   verify(sealedVerify.visible&&sealedVerify.enabled&&!plainVerify.visible&&!plainVerify.enabled)
   let rows=findChild(dialog,"catalogRows")
   tryVerify(()=>rows.count===2&&rows.itemAt(0)!==null)
   compare(findChild(rows.itemAt(0),"catalogRecordName").text,"a")

   // the plaintext verification path must not run against an encrypted catalog
   editorController.verifyCatalog()
   verify(!editorController.busy&&editorController.catalog.encrypted&&!editorController.catalogVerified)

   sealedVerify.clicked();tryVerify(()=>keys.visible)
   compare(keys.mode,"verify")
   keys.catalogIdentity=local(GMD_ECAT_KEY);verify(!decrypt.enabled)
   keys.recordIdentity=local(GMD_ECAT_RECORD_KEY);verify(decrypt.enabled)
   decrypt.clicked()
   tryVerify(()=>!editorController.busy&&editorController.catalogVerified,10000)
   tryVerify(()=>!keys.visible)
   compare(keys.recordIdentity.toString(),"")

   // swapped identities fail closed and clear earlier metadata and verification
   editorController.verifyEncryptedCatalog(local(GMD_ECAT_RECORD_KEY),local(GMD_ECAT_KEY))
   settled("not confirmed")
   verify(!editorController.catalogVerified&&!editorController.catalog.catalog_sha256&&!sealedVerify.enabled)
   editorController.inspectEncryptedCatalog(local(GMD_ECAT_NEW),local(GMD_ECAT_RECORD_KEY))
   settled("not confirmed");verify(!editorController.catalog.catalog_sha256)
   editorController.inspectEncryptedCatalog(local(GMD_ECAT_NEW),local(GMD_ECAT_OPEN_KEY))
   settled("not confirmed");verify(!editorController.catalog.catalog_sha256)
   editorController.inspectEncryptedCatalog(local(GMD_ECAT_BAD),local(GMD_ECAT_KEY))
   settled("not confirmed");verify(!editorController.catalog.catalog_sha256)
   // a well-formed plaintext-catalog reply to an encrypted request is not admitted
   editorController.inspectEncryptedCatalog(local(GMD_ECAT_CONFUSED),local(GMD_ECAT_KEY))
   settled("not confirmed");verify(!editorController.catalog.catalog_sha256)

   // a missing record is still listed, then denied by explicit verification
   editorController.inspectEncryptedCatalog(local(GMD_ECAT_MISSING),local(GMD_ECAT_KEY))
   settled("List opened")
   editorController.verifyEncryptedCatalog(local(GMD_ECAT_KEY),local(GMD_ECAT_RECORD_KEY))
   settled("Some versions are not the same");verify(!editorController.catalogVerified);verify(editorController.catalogStates.some(s=>s.state==="missing"))
   // a key that does not open the versions never makes them look right
   editorController.verifyEncryptedCatalog(local(GMD_ECAT_KEY),local(GMD_ECAT_KEY))
   settled("Some versions are not the same");verify(!editorController.catalogVerified&&editorController.catalogStates.every(s=>s.state!=="same"))

   // rejected before the engine starts: mixed types, duplicates, bad recipients, no identity
   function denied(records,key,to,destination){
    editorController.createEncryptedCatalog(local(destination||GMD_ECAT_NEW),records.map(local),key,to)
    verify(!editorController.busy);verify(editorController.catalogNotice.startsWith("Choose"))
   }
   denied([GMD_ECAT_PLAIN],local(GMD_ECAT_RECORD_KEY),GMD_ECAT_RECIPIENT)
   denied([GMD_ECAT_A,GMD_ECAT_A],local(GMD_ECAT_RECORD_KEY),GMD_ECAT_RECIPIENT)
   denied([],local(GMD_ECAT_RECORD_KEY),GMD_ECAT_RECIPIENT)
   denied([GMD_ECAT_A],"",GMD_ECAT_RECIPIENT)
   denied([GMD_ECAT_A],local(GMD_ECAT_RECORD_KEY),"age1invalid")
   denied([GMD_ECAT_A],local(GMD_ECAT_RECORD_KEY),GMD_ECAT_RECIPIENT+" "+GMD_ECAT_RECIPIENT)
   denied([GMD_ECAT_A],local(GMD_ECAT_RECORD_KEY),GMD_ECAT_RECIPIENT,GMD_ECAT_NEW.replace(".age",""))
   // existing destination is never overwritten
   editorController.createEncryptedCatalog(local(GMD_ECAT_NEW),[local(GMD_ECAT_A)],local(GMD_ECAT_RECORD_KEY),GMD_ECAT_RECIPIENT)
   settled("not confirmed")

   // narrow windows wrap the catalog actions inside the dialog
   window.width=360;window.height=640
   let actions=findChild(dialog,"catalogActions")
   tryVerify(()=>actions.width>0&&actions.width<=window.width)
   for(let i=0;i<actions.children.length;++i){let b=actions.children[i];tryVerify(()=>b.x>=0&&b.x+b.width<=actions.width+0.5)}

   editorController.inspectEncryptedCatalog(local(GMD_ECAT_NEW),local(GMD_ECAT_KEY))
   settled("List opened")
   dialog.close();tryVerify(()=>!dialog.visible)
   verify(!editorController.catalog.catalog_sha256&&!editorController.catalog.encrypted&&!editorController.catalogVerified)
   compare(source.text,draft);verify(editorController.dirty);verify(editorController.valid)

   // the unsaved-changes prompt stays usable, and keeps the draft, at the same narrow width
   window.close()
   let prompt=findChild(window,"closePrompt")
   tryVerify(()=>prompt.visible&&prompt.opened)
   let discard=findChild(prompt,"discardDraft")
   let at=discard.mapToItem(null,0,0)
   verify(at.x>=0&&at.x+discard.width<=window.width&&at.y>=0&&at.y+discard.height<=window.height)
   prompt.close();tryVerify(()=>!prompt.visible)
   verify(window.visible);compare(source.text,draft)

   // an engine that can no longer start leaves no catalog state behind and keeps the draft
   editorController.inspectEncryptedCatalog(local(GMD_ECAT_VANISH),local(GMD_ECAT_KEY))
   settled("not confirmed")
   editorController.inspectEncryptedCatalog(local(GMD_ECAT_NEW),local(GMD_ECAT_KEY))
   settled("engine could not start")
   verify(!editorController.catalog.catalog_sha256&&!editorController.catalogVerified)
   compare(source.text,draft);verify(editorController.dirty)
  }
 }
}
