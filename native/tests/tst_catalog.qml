import QtQuick
import QtTest
import "../qml"
Item{
 id:view;width:1100;height:800
 Component{id:editorWindow;EditorMain{controller:editorController}}
 TestCase{
  name:"NativeRevisionCatalog";when:windowShown
  function test_catalog(){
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
   let verifyButton=findChild(dialog,"verifyCatalog")
   verify(!verifyButton.enabled)
   findChild(dialog,"createCatalog").clicked()
   let create=findChild(window,"catalogCreate")
   tryVerify(()=>create.visible)
   let confirm=findChild(create,"confirmCatalogCreate")
   verify(!confirm.enabled)
   create.records=["file://"+GMD_CAT_RIGHT,"file://"+GMD_CAT_LEFT]
   create.destination="file://"+GMD_CAT_NEW
   verify(confirm.enabled)
   create.reject();tryVerify(()=>!create.visible)
   verify(!verifyButton.enabled)
   findChild(dialog,"createCatalog").clicked()
   tryVerify(()=>create.visible)
   create.records=["file://"+GMD_CAT_RIGHT,"file://"+GMD_CAT_LEFT]
   create.destination="file://"+GMD_CAT_NEW
   confirm.clicked()
   tryVerify(()=>!editorController.busy&&verifyButton.enabled,10000)
   verify(!editorController.catalogVerified)
   let rows=findChild(dialog,"catalogRows")
   tryVerify(()=>rows.count===2&&rows.itemAt(0)!==null)
   compare(findChild(rows.itemAt(0),"catalogRecordName").text,"a.gmdrev")
   verifyButton.clicked()
   tryVerify(()=>!editorController.busy&&editorController.catalogVerified,10000)
   editorController.inspectCatalog("file://"+GMD_CAT_NEW)
   tryVerify(()=>!editorController.busy&&verifyButton.enabled&&!editorController.catalogVerified,10000)
   editorController.inspectCatalog("file://"+GMD_CAT_MISSING)
   tryVerify(()=>!editorController.busy&&verifyButton.enabled,10000)
   verify(!editorController.catalogVerified)
   verifyButton.clicked()
   tryVerify(()=>!editorController.busy&&editorController.catalogNotice.includes("not confirmed"),10000)
   verify(!verifyButton.enabled)
   editorController.inspectCatalog("file://"+GMD_CAT_BAD)
   tryVerify(()=>!editorController.busy&&editorController.catalogNotice.includes("not confirmed"),10000)
   verify(!verifyButton.enabled)
   editorController.createCatalog("file://"+GMD_CAT_NEW,["file://"+GMD_CAT_LEFT,"file://"+GMD_CAT_LEFT])
   verify(!editorController.busy&&!verifyButton.enabled)
   editorController.createCatalog("file://"+GMD_CAT_NEW,["file://"+GMD_CAT_LEFT])
   tryVerify(()=>!editorController.busy&&editorController.catalogNotice.includes("not confirmed"),10000)
   editorController.inspectCatalog("file://"+GMD_CAT_NEW)
   tryVerify(()=>!editorController.busy&&verifyButton.enabled,10000)
   dialog.close();tryVerify(()=>!dialog.visible)
   verify(!editorController.catalog.catalog_sha256&&!editorController.catalogVerified)
   compare(source.text,draft);verify(editorController.dirty);verify(editorController.valid)
  }
 }
}
