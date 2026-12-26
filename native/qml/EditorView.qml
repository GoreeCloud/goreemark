import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Dialogs
Pane{
 id:root
 required property var controller
 FileDialog{
  id:destination;fileMode:FileDialog.SaveFile;nameFilters:["GoreeMark (*.gmd)"];defaultSuffix:"gmd"
  onAccepted:controller.saveUrl(selectedFile)
 }
 FileDialog{
  id:replacementBackup;title:"Choose new private backup";fileMode:FileDialog.SaveFile;nameFilters:["GoreeMark (*.gmd)"];defaultSuffix:"gmd"
  onAccepted:guardedSave.backup=selectedFile
 }
 FileDialog{
  id:replacementReceipt;title:"Choose new private intent receipt";fileMode:FileDialog.SaveFile;nameFilters:["Save intent (*.gmdtxn)"];defaultSuffix:"gmdtxn"
  onAccepted:guardedSave.receipt=selectedFile
 }
 Dialog{
  id:guardedSave;objectName:"guardedSaveDialog";property url backup;property url receipt
  title:"Experimental replace original";modal:true;anchors.centerIn:parent;width:Math.min(560,root.width-24);height:Math.min(550,root.height-24)
  standardButtons:Dialog.Cancel
  onClosed:{backup="";receipt="";replaceConsent.checked=false}
  contentItem:ScrollView{
   clip:true;contentWidth:availableWidth
   ColumnLayout{
    width:guardedSave.availableWidth
    Label{text:"This replaces the original plaintext file. Use only a trusted private local directory with cooperating writers. Not for shared or synced storage. Inode, ACLs, extended attributes and power-loss behavior are not qualified.";wrapMode:Text.Wrap;Layout.fillWidth:true}
    Label{text:"Original: "+controller.documentPath;wrapMode:Text.WrapAnywhere;Layout.fillWidth:true;textFormat:Text.PlainText}
    DialogButton{text:"Choose new backup…";onClicked:replacementBackup.open()}
    Label{text:guardedSave.backup.toString();wrapMode:Text.WrapAnywhere;Layout.fillWidth:true;textFormat:Text.PlainText}
    DialogButton{text:"Choose new intent receipt…";onClicked:replacementReceipt.open()}
    Label{text:guardedSave.receipt.toString();wrapMode:Text.WrapAnywhere;Layout.fillWidth:true;textFormat:Text.PlainText}
    CheckBox{id:replaceConsent;objectName:"replaceConsent";text:"I confirm private local replacement and plaintext backup.";Layout.fillWidth:true}
    DialogButton{objectName:"confirmGuardedSave";text:"Replace original with verified backup";Layout.fillWidth:true
     enabled:replaceConsent.checked&&guardedSave.backup.toString()!==""&&guardedSave.receipt.toString()!==""&&controller.valid&&controller.dirty
     onClicked:{controller.replaceLocalConfirmed(guardedSave.backup,guardedSave.receipt,replaceConsent.checked);guardedSave.close()}}
   }
  }
 }
 FileDialog{
  id:snapshotPicker;fileMode:FileDialog.SaveFile;nameFilters:["Revision snapshot (*.gmdrev)"];defaultSuffix:"gmdrev"
  onAccepted:{snapshotConfirm.chosen=selectedFile;snapshotConfirm.open()}
 }
 Dialog{
  id:snapshotConfirm;objectName:"snapshotConfirm";property url chosen
  title:"Save plaintext revision snapshot?";modal:true;anchors.centerIn:parent;width:Math.min(420,root.width-24);height:250
  standardButtons:Dialog.Ok|Dialog.Cancel
  contentItem:Label{text:"Create a new validated revision record containing unencrypted document text. Use a trusted private directory. The original and existing copies are not overwritten.";wrapMode:Text.Wrap}
  onAccepted:controller.snapshotUrl(chosen)
  onClosed:chosen=""
 }
 FileDialog{
  id:encryptedSnapshotPicker;fileMode:FileDialog.SaveFile;nameFilters:["Encrypted revision (*.gmdrev.age)"];defaultSuffix:"gmdrev.age"
  onAccepted:{encryptedSnapshot.chosen=selectedFile;encryptedSnapshot.open()}
 }
 Dialog{
  id:encryptedSnapshot;objectName:"encryptedSnapshot";property url chosen
  title:"Create encrypted revision";modal:true;anchors.centerIn:parent;width:Math.min(430,root.width-24);height:Math.min(340,root.height-24)
  standardButtons:Dialog.Cancel
  onClosed:{revisionRecipients.text="";chosen=""}
  ColumnLayout{
   width:parent.width
   Label{text:"Enter trusted public age recipients. A new encrypted validated snapshot is created; existing files are preserved.";wrapMode:Text.Wrap;Layout.fillWidth:true}
   Lines{id:revisionRecipients;objectName:"revisionRecipients";textFormat:TextEdit.PlainText;wrapMode:TextEdit.WrapAnywhere;Layout.fillWidth:true;Layout.preferredHeight:100;Accessible.name:"Trusted public revision recipients"}
   DialogButton{objectName:"confirmEncryptedSnapshot";text:"Encrypt snapshot";enabled:revisionRecipients.text.trim().length>0&&revisionRecipients.text.length<=1040;onClicked:{controller.snapshotEncryptedRevision(encryptedSnapshot.chosen,revisionRecipients.text);encryptedSnapshot.close()}}
  }
 }
 FileDialog{
  id:encryptedHistoryPicker;fileMode:FileDialog.OpenFile;nameFilters:["Encrypted revision (*.gmdrev.age)"]
  onAccepted:{protectedAction.mode="inspect";protectedAction.record=selectedFile;protectedAction.open()}
 }
 FileDialog{
  id:encryptedComparePicker;fileMode:FileDialog.OpenFile;nameFilters:["Encrypted revision (*.gmdrev.age)"]
  onAccepted:{protectedAction.mode="compare";protectedAction.record=selectedFile;protectedAction.open()}
 }
 FileDialog{
  id:plaintextExportPicker;fileMode:FileDialog.SaveFile;nameFilters:["Plaintext GoreeMark (*.gmd)"];defaultSuffix:"gmd"
  onAccepted:{protectedAction.mode="export";protectedAction.record=selectedFile;protectedAction.open()}
 }
 FileDialog{id:leftIdentityPicker;title:"Choose private identity for selected revision";fileMode:FileDialog.OpenFile;onAccepted:protectedAction.leftIdentity=selectedFile}
 FileDialog{id:rightIdentityPicker;title:"Choose private identity for compared revision";fileMode:FileDialog.OpenFile;onAccepted:protectedAction.rightIdentity=selectedFile}
 Dialog{
  id:protectedAction;objectName:"protectedAction"
  property string mode:"inspect";property url record;property url leftIdentity;property url rightIdentity
  title:mode==="export"?"Confirm unencrypted plaintext export":mode==="compare"?"Compare encrypted revisions":"Inspect encrypted revision"
  modal:true;anchors.centerIn:parent;width:Math.min(430,root.width-24);height:Math.min(350,root.height-24)
  standardButtons:Dialog.Cancel
  onClosed:{record="";leftIdentity="";rightIdentity=""}
  ColumnLayout{
   width:parent.width
   Label{text:protectedAction.mode==="export"?"WARNING: the new .gmd copy will be UNENCRYPTED. Choose a private destination. The encrypted snapshot and current draft remain unchanged.":protectedAction.mode==="compare"?"Select identities for both revisions. Decrypted changed lines will be displayed locally.":"Choose the private identity for this encrypted record. The inspection displays metadata only.";wrapMode:Text.Wrap;Layout.fillWidth:true}
   DialogButton{text:protectedAction.leftIdentity.toString()?"Identity selected · change":"Choose private identity";onClicked:leftIdentityPicker.open()}
   DialogButton{visible:protectedAction.mode==="compare";text:protectedAction.rightIdentity.toString()?"Other identity selected · change":"Choose other private identity";onClicked:rightIdentityPicker.open()}
   DialogButton{objectName:"confirmProtectedAction";text:protectedAction.mode==="export"?"Export UNENCRYPTED copy":protectedAction.mode==="compare"?"Decrypt and compare":"Inspect";enabled:protectedAction.leftIdentity.toString()!==""&&(protectedAction.mode!=="compare"||protectedAction.rightIdentity.toString()!=="")
    onClicked:{
     if(protectedAction.mode==="inspect")controller.inspectEncryptedRevision(protectedAction.record,protectedAction.leftIdentity)
     else if(protectedAction.mode==="compare")controller.compareEncryptedRevision(protectedAction.record,protectedAction.leftIdentity,protectedAction.rightIdentity)
     else controller.exportEncryptedRevisionPlaintext(protectedAction.record,protectedAction.leftIdentity)
     protectedAction.close()
    }}
  }
 }
 FileDialog{
  id:receiptPicker;fileMode:FileDialog.OpenFile;nameFilters:["Save intent (*.gmdtxn)"]
  onAccepted:controller.readReceipt(selectedFile)
 }
 FileDialog{
  id:recoveredPicker;fileMode:FileDialog.SaveFile;nameFilters:["Plaintext GoreeMark (*.gmd)"];defaultSuffix:"gmd"
  onAccepted:{recoveryConfirm.chosen=selectedFile;recoveryConfirm.open()}
 }
 Dialog{
  id:recoveryConfirm;objectName:"transactionConfirm";property url chosen;property bool useBackup:false
  title:"Confirm plaintext recovery copy";modal:true;anchors.centerIn:parent;width:Math.min(430,root.width-24);height:Math.min(250,root.height-24)
  standardButtons:Dialog.Ok|Dialog.Cancel
  contentItem:Label{text:"Recover the validated candidate into a new private UNENCRYPTED document. The selected receipt, original, backup, stage and current draft are preserved. This is not a transaction replay.";wrapMode:Text.Wrap}
  onAccepted:controller.recoverReceiptCopy(chosen,useBackup)
  onClosed:chosen=""
 }
 Dialog{
  id:transactionDialog;objectName:"transactionDialog";title:"Interrupted save recovery"
  modal:true;anchors.centerIn:parent;width:Math.min(650,root.width-24);height:Math.min(650,root.height-24)
  closePolicy:controller.busy?Popup.NoAutoClose:Popup.CloseOnEscape|Popup.CloseOnPressOutside
  footer:DialogButtonBox{DialogButton{text:"Close";enabled:!controller.busy;onClicked:transactionDialog.close()}}
  onClosed:controller.clearTransaction()
  contentItem:ScrollView{
   clip:true;contentWidth:availableWidth
   ColumnLayout{
    width:transactionDialog.availableWidth
    Label{text:"Select a trusted local save intent. An intent is not proof of completion. No automatic scanning, replacement or cleanup.";wrapMode:Text.Wrap;Layout.fillWidth:true}
    DialogButton{text:"Read receipt…";enabled:!controller.busy;onClicked:receiptPicker.open()}
    Label{objectName:"transactionNotice";text:controller.transactionNotice;wrapMode:Text.Wrap;Layout.fillWidth:true;textFormat:Text.PlainText}
    Label{objectName:"transactionDetails";visible:!!controller.transactionIntent.record_sha256;Layout.fillWidth:true;wrapMode:Text.WrapAnywhere;textFormat:Text.PlainText
     text:controller.transactionIntent.record_sha256?"Source: "+controller.transactionIntent.source+"\nBackup: "+controller.transactionIntent.backup+"\nStage: "+controller.transactionIntent.stage+"\nOriginal SHA-256: "+controller.transactionIntent.before+"\nCandidate SHA-256: "+controller.transactionIntent.after+"\nReceipt SHA-256: "+controller.transactionIntent.record_sha256:""}
    DialogButton{objectName:"inspectTransaction";text:"Inspect these listed files";enabled:!!controller.transactionIntent.record_sha256&&!controller.busy;onClicked:controller.inspectReceiptFiles()}
    Label{objectName:"transactionStates";visible:!!controller.transactionInspection.pattern;Layout.fillWidth:true;wrapMode:Text.Wrap;textFormat:Text.PlainText
     text:controller.transactionInspection.pattern?"Source: "+controller.transactionInspection.source.state+"\nBackup: "+controller.transactionInspection.backup.state+"\nStage: "+controller.transactionInspection.stage.state:""}
    DialogButton{objectName:"recoverFromSource";text:"Recover new copy using original";enabled:!!controller.transactionInspection.stage&&controller.transactionInspection.stage.state==="candidate"&&controller.transactionInspection.source.state==="original"&&!controller.busy;Layout.fillWidth:true
     onClicked:{recoveryConfirm.useBackup=false;recoveredPicker.open()}}
    DialogButton{objectName:"recoverFromBackup";text:"Recover new copy using backup";enabled:!!controller.transactionInspection.stage&&controller.transactionInspection.stage.state==="candidate"&&controller.transactionInspection.backup.state==="original"&&!controller.busy;Layout.fillWidth:true
     onClicked:{recoveryConfirm.useBackup=true;recoveredPicker.open()}}
   }
  }
 }
 FileDialog{
  id:catalogPicker;fileMode:FileDialog.OpenFile;nameFilters:["Revision catalog (*.gmdcat)"]
  onAccepted:controller.inspectCatalog(selectedFile)
 }
 FileDialog{
  id:catalogRecords;fileMode:FileDialog.OpenFiles;nameFilters:["Plaintext revisions (*.gmdrev)"]
  onAccepted:catalogCreate.records=selectedFiles
 }
 FileDialog{
  id:catalogDestination;fileMode:FileDialog.SaveFile;nameFilters:["Revision catalog (*.gmdcat)"];defaultSuffix:"gmdcat"
  onAccepted:catalogCreate.destination=selectedFile
 }
 Dialog{
  id:catalogCreate;objectName:"catalogCreate";property var records:[];property url destination
  title:"Create private plaintext revision catalog";modal:true;anchors.centerIn:parent;width:Math.min(540,root.width-24);height:Math.min(480,root.height-24)
  standardButtons:Dialog.Cancel
  onClosed:{catalogCreate.records=[];catalogCreate.destination=""}
  contentItem:ScrollView{
   clip:true;contentWidth:availableWidth
   ColumnLayout{
    width:catalogCreate.availableWidth
    Label{text:"Select 1–32 plaintext revision files and a new catalog in the same private local directory. Filenames and revision digests are sensitive. No encrypted records or automatic discovery.";wrapMode:Text.Wrap;Layout.fillWidth:true}
    DialogButton{text:"Select revision files…";onClicked:catalogRecords.open()}
    Repeater{model:catalogCreate.records;delegate:Label{required property var modelData;text:modelData.toString();textFormat:Text.PlainText;wrapMode:Text.WrapAnywhere;Layout.fillWidth:true}}
    DialogButton{text:"Choose new catalog…";onClicked:catalogDestination.open()}
    Label{text:catalogCreate.destination.toString();textFormat:Text.PlainText;wrapMode:Text.WrapAnywhere;Layout.fillWidth:true}
    DialogButton{objectName:"confirmCatalogCreate";text:"Create new catalog";enabled:catalogCreate.records.length>0&&catalogCreate.records.length<=32&&catalogCreate.destination.toString()!==""&&!controller.busy
     onClicked:{controller.createCatalog(catalogCreate.destination,catalogCreate.records);catalogCreate.close()}}
   }
  }
 }
 FileDialog{
  id:encryptedCatalogPicker;fileMode:FileDialog.OpenFile;nameFilters:["Encrypted catalog (*.gmdcat.age)"]
  onAccepted:{catalogKeys.mode="inspect";catalogKeys.record=selectedFile;catalogKeys.open()}
 }
 FileDialog{
  id:encryptedCatalogRecords;fileMode:FileDialog.OpenFiles;nameFilters:["Encrypted revisions (*.gmdrev.age)"]
  onAccepted:encryptedCatalogCreate.records=selectedFiles
 }
 FileDialog{
  id:encryptedCatalogDestination;fileMode:FileDialog.SaveFile;nameFilters:["Encrypted catalog (*.gmdcat.age)"];defaultSuffix:"gmdcat.age"
  onAccepted:encryptedCatalogCreate.destination=selectedFile
 }
 FileDialog{id:encryptedCatalogRecordKey;title:"Choose private identity for the selected records";fileMode:FileDialog.OpenFile;onAccepted:encryptedCatalogCreate.recordIdentity=selectedFile}
 FileDialog{id:catalogKeyPicker;title:"Choose private identity for the catalog";fileMode:FileDialog.OpenFile;onAccepted:catalogKeys.catalogIdentity=selectedFile}
 FileDialog{id:catalogRecordKeyPicker;title:"Choose private identity for the listed records";fileMode:FileDialog.OpenFile;onAccepted:catalogKeys.recordIdentity=selectedFile}
 Dialog{
  id:encryptedCatalogCreate;objectName:"encryptedCatalogCreate";property var records:[];property url destination;property url recordIdentity
  title:"Create encrypted revision catalog";modal:true;anchors.centerIn:parent;width:Math.min(540,root.width-24);height:Math.min(560,root.height-24)
  standardButtons:Dialog.Cancel
  onClosed:{encryptedCatalogCreate.records=[];encryptedCatalogCreate.destination="";encryptedCatalogCreate.recordIdentity="";catalogRecipient.text=""}
  contentItem:ScrollView{
   clip:true;contentWidth:availableWidth
   ColumnLayout{
    width:encryptedCatalogCreate.availableWidth
    Label{text:"Select 1–32 encrypted revision files and a new catalog in the same private local directory. One private identity must open every selected record. Only the encrypted catalog is written; no plaintext copy is created.";wrapMode:Text.Wrap;Layout.fillWidth:true}
    DialogButton{text:"Select encrypted revisions…";onClicked:encryptedCatalogRecords.open()}
    Repeater{model:encryptedCatalogCreate.records;delegate:Label{required property var modelData;text:modelData.toString();textFormat:Text.PlainText;wrapMode:Text.WrapAnywhere;Layout.fillWidth:true}}
    DialogButton{text:encryptedCatalogCreate.recordIdentity.toString()?"Record identity selected · change":"Choose private record identity…";onClicked:encryptedCatalogRecordKey.open()}
    Label{id:catalogRecipientLabel;text:"Public age recipient for the catalog. Use one whose private identity you keep; without it the catalog cannot be opened.";wrapMode:Text.Wrap;Layout.fillWidth:true}
    TextField{id:catalogRecipient;objectName:"catalogRecipient";placeholderText:"age1…";maximumLength:128;Layout.fillWidth:true;Accessible.name:"Public age recipient for the catalog";Accessible.description:catalogRecipientLabel.text}
    DialogButton{text:"Choose new encrypted catalog…";onClicked:encryptedCatalogDestination.open()}
    Label{text:encryptedCatalogCreate.destination.toString();textFormat:Text.PlainText;wrapMode:Text.WrapAnywhere;Layout.fillWidth:true}
    DialogButton{objectName:"confirmEncryptedCatalogCreate";text:"Create encrypted catalog"
     enabled:encryptedCatalogCreate.records.length>0&&encryptedCatalogCreate.records.length<=32&&encryptedCatalogCreate.destination.toString()!==""&&encryptedCatalogCreate.recordIdentity.toString()!==""&&catalogRecipient.text.trim().length>0&&!controller.busy
     onClicked:{controller.createEncryptedCatalog(encryptedCatalogCreate.destination,encryptedCatalogCreate.records,encryptedCatalogCreate.recordIdentity,catalogRecipient.text);encryptedCatalogCreate.close()}}
   }
  }
 }
 Dialog{
  id:catalogKeys;objectName:"catalogKeys"
  property string mode:"inspect";property url record;property url catalogIdentity;property url recordIdentity
  title:mode==="verify"?"Verify encrypted records":"Inspect encrypted catalog"
  modal:true;anchors.centerIn:parent;width:Math.min(430,root.width-24);height:Math.min(360,root.height-24)
  standardButtons:Dialog.Cancel
  onClosed:{catalogKeys.record="";catalogKeys.catalogIdentity="";catalogKeys.recordIdentity=""}
  contentItem:ScrollView{
   clip:true;contentWidth:availableWidth
   ColumnLayout{
    width:catalogKeys.availableWidth
    Label{text:catalogKeys.mode==="verify"?"Select the catalog identity and the identity that opens the listed records. Records are decrypted in memory for checking and are not displayed or saved. Identities are not remembered.":"Select the private identity for this catalog. Decrypted filenames and revision digests are displayed locally; listed records are not opened. The identity is not remembered.";wrapMode:Text.Wrap;Layout.fillWidth:true}
    DialogButton{text:catalogKeys.catalogIdentity.toString()?"Catalog identity selected · change":"Choose private catalog identity…";onClicked:catalogKeyPicker.open()}
    DialogButton{visible:catalogKeys.mode==="verify";text:catalogKeys.recordIdentity.toString()?"Record identity selected · change":"Choose private record identity…";onClicked:catalogRecordKeyPicker.open()}
    DialogButton{objectName:"confirmCatalogKeys";text:catalogKeys.mode==="verify"?"Decrypt and verify records":"Decrypt catalog metadata"
     enabled:catalogKeys.catalogIdentity.toString()!==""&&(catalogKeys.mode!=="verify"||catalogKeys.recordIdentity.toString()!=="")&&!controller.busy
     onClicked:{
      if(catalogKeys.mode==="verify")controller.verifyEncryptedCatalog(catalogKeys.catalogIdentity,catalogKeys.recordIdentity)
      else controller.inspectEncryptedCatalog(catalogKeys.record,catalogKeys.catalogIdentity)
      catalogKeys.close()
     }}
   }
  }
 }
 Dialog{
  id:catalogDialog;objectName:"catalogDialog";title:"Revision catalogs"
  modal:true;anchors.centerIn:parent;width:Math.min(700,root.width-24);height:Math.min(650,root.height-24)
  closePolicy:controller.busy?Popup.NoAutoClose:Popup.CloseOnEscape|Popup.CloseOnPressOutside
  footer:DialogButtonBox{DialogButton{text:"Close";enabled:!controller.busy;onClicked:catalogDialog.close()}}
  onClosed:controller.clearCatalog()
  contentItem:ScrollView{
   clip:true;contentWidth:availableWidth
   ColumnLayout{
    width:catalogDialog.availableWidth
    Label{text:"Explicit private revision catalogs. Plaintext catalogs list plaintext revisions; encrypted catalogs list encrypted revisions and need a private identity to open. Metadata inspection does not open listed records. Verification checks bytes at the time of the operation, not sender, ancestry or complete history.";wrapMode:Text.Wrap;Layout.fillWidth:true}
    Flow{
     objectName:"catalogActions";Layout.fillWidth:true;spacing:6
     DialogButton{text:"Create catalog…";objectName:"createCatalog";enabled:!controller.busy;onClicked:catalogCreate.open()}
     DialogButton{text:"Inspect catalog…";enabled:!controller.busy;onClicked:catalogPicker.open()}
     DialogButton{text:"Create encrypted catalog…";objectName:"createEncryptedCatalog";enabled:!controller.busy;onClicked:encryptedCatalogCreate.open()}
     DialogButton{text:"Inspect encrypted catalog…";objectName:"inspectEncryptedCatalog";enabled:!controller.busy;onClicked:encryptedCatalogPicker.open()}
    }
    Label{objectName:"catalogStatus";text:controller.catalogNotice;wrapMode:Text.Wrap;Layout.fillWidth:true;textFormat:Text.PlainText}
    Label{visible:!!controller.catalog.catalog_sha256;text:(controller.catalog.encrypted?"Encrypted catalog · manifest SHA-256: ":"Catalog SHA-256: ")+(controller.catalog.catalog_sha256||"");wrapMode:Text.WrapAnywhere;Layout.fillWidth:true;textFormat:Text.PlainText}
    Repeater{
     objectName:"catalogRows";model:controller.catalog.entries||[]
     delegate:ColumnLayout{
      required property var modelData;Layout.fillWidth:true
      Label{objectName:"catalogRecordName";text:modelData.name;textFormat:Text.PlainText;wrapMode:Text.WrapAnywhere;Layout.fillWidth:true;font.bold:true}
      Label{text:"Revision: "+modelData.revision+"\nRecorded parent: "+modelData.parent+"\nRecord SHA-256: "+modelData.file_sha256+"\n"+modelData.bytes+" bytes · "+modelData.lines+" lines · "+modelData.newline;textFormat:Text.PlainText;wrapMode:Text.WrapAnywhere;Layout.fillWidth:true}
     }
    }
    DialogButton{objectName:"verifyCatalog";visible:!controller.catalog.encrypted;text:"Verify all listed records";enabled:!!controller.catalog.catalog_sha256&&!controller.catalog.encrypted&&!controller.busy;onClicked:controller.verifyCatalog()}
    DialogButton{objectName:"verifyEncryptedCatalog";visible:!!controller.catalog.encrypted;text:"Verify all encrypted records…";enabled:!!controller.catalog.catalog_sha256&&!!controller.catalog.encrypted&&!controller.busy;onClicked:{catalogKeys.mode="verify";catalogKeys.open()}}
    Label{visible:controller.catalogVerified;text:"Listed records matched during last verification. Reverify after changes.";wrapMode:Text.Wrap;Layout.fillWidth:true}
   }
  }
 }
 FileDialog{
  id:historyPicker;fileMode:FileDialog.OpenFile;nameFilters:["Revision snapshot (*.gmdrev)"]
  onAccepted:controller.inspectRevision(selectedFile)
 }
 FileDialog{
  id:identityDestination;title:"Choose new copy";fileMode:FileDialog.SaveFile;nameFilters:["GoreeMark (*.gmd)"];defaultSuffix:"gmd"
  onAccepted:identityDialog.destination=selectedFile
 }
 Dialog{
  id:identityDialog;objectName:"identityDialog";property url destination
  // read from the visible choice, so the action always matches what is shown
  readonly property string change:controller.documentId===""?"assign":removeId.checked?"remove":"renew"
  title:"Document ID";modal:true;anchors.centerIn:parent;width:Math.min(480,root.width-24);height:Math.min(520,root.height-24)
  closePolicy:controller.busy?Popup.NoAutoClose:Popup.CloseOnEscape|Popup.CloseOnPressOutside
  footer:DialogButtonBox{DialogButton{text:"Close";enabled:!controller.busy;onClicked:identityDialog.close()}}
  onOpened:renewId.checked=true
  onClosed:{identityDialog.destination="";controller.clearIdentity()}
  contentItem:ScrollView{
   clip:true;contentWidth:availableWidth
   ColumnLayout{
    width:identityDialog.availableWidth
    Label{objectName:"currentIdentity";text:"Current ID: "+(controller.documentId||"none");textFormat:Text.PlainText;wrapMode:Text.WrapAnywhere;Layout.fillWidth:true}
    Label{text:"An ID keeps a document recognizable across revisions and copies. Anyone holding two copies with the same ID can link them. It does not prove who wrote the document. Each change saves a new copy; the open document is not changed.";wrapMode:Text.Wrap;Layout.fillWidth:true}
    Label{objectName:"assignIdentity";visible:controller.documentId==="";text:"The copy gets a new random ID.";wrapMode:Text.Wrap;Layout.fillWidth:true}
    RadioButton{id:renewId;objectName:"renewIdentity";visible:controller.documentId!=="";text:"Give the copy a different ID";checked:true}
    RadioButton{id:removeId;objectName:"removeIdentity";visible:controller.documentId!=="";text:"Remove the ID (author and other details stay)"}
    DialogButton{text:"Choose new copy…";enabled:!controller.busy;onClicked:identityDestination.open()}
    Label{text:identityDialog.destination.toString();textFormat:Text.PlainText;wrapMode:Text.WrapAnywhere;Layout.fillWidth:true}
    Label{visible:controller.dirty;text:"Save your changes first. The copy is made from the saved document.";wrapMode:Text.Wrap;Layout.fillWidth:true}
    DialogButton{objectName:"confirmIdentity";text:"Save new copy";enabled:identityDialog.destination.toString()!==""&&controller.valid&&!controller.dirty
     onClicked:controller.saveIdentityCopy(identityDialog.destination,identityDialog.change)}
    Label{objectName:"identityStatus";text:controller.identityNotice;textFormat:Text.PlainText;wrapMode:Text.Wrap;Layout.fillWidth:true}
   }
  }
 }
 FileDialog{id:chainRecordPicker;title:"Choose signed revision";fileMode:FileDialog.OpenFile;nameFilters:["Revision snapshot (*.gmdrev)"];onAccepted:signedHistory.record=selectedFile}
 FileDialog{id:chainSignaturePicker;title:"Choose its signature";fileMode:FileDialog.OpenFile;nameFilters:["SSH signature (*.sig)","All files (*)"];onAccepted:signedHistory.signature=selectedFile}
 FileDialog{id:chainKeyPicker;title:"Choose its trusted public key";fileMode:FileDialog.OpenFile;nameFilters:["OpenSSH public key (*.pub)","All files (*)"];onAccepted:signedHistory.key=selectedFile}
 Dialog{
  id:signedHistory;objectName:"signedHistory";property var items:[];property url record;property url signature;property url key
  title:"Verify signed history";modal:true;anchors.centerIn:parent;width:Math.min(720,root.width-24);height:Math.min(680,root.height-24)
  closePolicy:controller.busy?Popup.NoAutoClose:Popup.CloseOnEscape|Popup.CloseOnPressOutside
  footer:DialogButtonBox{DialogButton{text:"Close";enabled:!controller.busy;onClicked:signedHistory.close()}}
  onClosed:{signedHistory.items=[];signedHistory.record="";signedHistory.signature="";signedHistory.key="";controller.clearHistory()}
  contentItem:ScrollView{
   clip:true;contentWidth:availableWidth
   ColumnLayout{
    width:signedHistory.availableWidth
    Label{text:"Add 1–32 signed revisions, oldest first. Each must link to the one before it. Get every public key from its owner another way. The key stays selected for the next revision.";wrapMode:Text.Wrap;Layout.fillWidth:true}
    Flow{
     Layout.fillWidth:true;spacing:6
     DialogButton{text:"Choose revision…";enabled:!controller.busy;onClicked:chainRecordPicker.open()}
     DialogButton{text:"Choose signature…";enabled:!controller.busy;onClicked:chainSignaturePicker.open()}
     DialogButton{text:"Choose public key…";enabled:!controller.busy;onClicked:chainKeyPicker.open()}
    }
    Label{text:"Revision: "+signedHistory.record+"\nSignature: "+signedHistory.signature+"\nPublic key: "+signedHistory.key;textFormat:Text.PlainText;wrapMode:Text.WrapAnywhere;Layout.fillWidth:true}
    Flow{
     objectName:"chainActions";Layout.fillWidth:true;spacing:6
     DialogButton{objectName:"addSignedRevision";text:"Add to history";enabled:!controller.busy&&signedHistory.items.length<32&&signedHistory.record.toString()!==""&&signedHistory.signature.toString()!==""&&signedHistory.key.toString()!==""
      onClicked:{controller.clearHistory();signedHistory.items=signedHistory.items.concat([{record:signedHistory.record,signature:signedHistory.signature,key:signedHistory.key}]);signedHistory.record="";signedHistory.signature=""}}
     DialogButton{objectName:"removeSignedRevision";text:"Remove last";enabled:!controller.busy&&signedHistory.items.length>0;onClicked:{controller.clearHistory();signedHistory.items=signedHistory.items.slice(0,-1)}}
     DialogButton{objectName:"confirmSignedHistory";text:"Verify history";enabled:!controller.busy&&signedHistory.items.length>0;onClicked:controller.verifySignedHistory(signedHistory.items)}
    }
    Repeater{model:signedHistory.items;delegate:Label{required property int index;required property var modelData;text:(index+1)+". "+modelData.record+"\nKey: "+modelData.key;textFormat:Text.PlainText;wrapMode:Text.WrapAnywhere;Layout.fillWidth:true}}
    Label{objectName:"signedHistoryStatus";text:controller.historyNotice;textFormat:Text.PlainText;wrapMode:Text.Wrap;Layout.fillWidth:true}
    Repeater{
     objectName:"signedHistoryRows";model:controller.signedChain.entries||[]
     delegate:Label{objectName:"signedHistoryRow";required property int index;required property var modelData
      text:"Verified "+(index+1)+" · signer "+modelData.signer+"\nRevision: "+modelData.revision+"\nParent: "+modelData.parent+"\nDocument ID: "+(modelData.document_id||"none");textFormat:Text.PlainText;wrapMode:Text.WrapAnywhere;Layout.fillWidth:true}
    }
   }
  }
 }
 FileDialog{id:signedRecordPicker;title:"Choose signed revision";fileMode:FileDialog.OpenFile;nameFilters:["Revision snapshot (*.gmdrev)"];onAccepted:signedRevision.record=selectedFile}
 FileDialog{id:signaturePicker;title:"Choose detached signature";fileMode:FileDialog.OpenFile;nameFilters:["SSH signature (*.sig)","All files (*)"];onAccepted:signedRevision.signature=selectedFile}
 FileDialog{id:trustedKeyPicker;title:"Choose trusted public key";fileMode:FileDialog.OpenFile;nameFilters:["OpenSSH public key (*.pub)","All files (*)"];onAccepted:signedRevision.trustedKey=selectedFile}
 Dialog{
  id:signedRevision;objectName:"signedRevision";property url record;property url signature;property url trustedKey
  title:"Verify signed revision";modal:true;anchors.centerIn:parent;width:Math.min(460,root.width-24);height:Math.min(440,root.height-24)
  standardButtons:Dialog.Cancel
  onClosed:{signedRevision.record="";signedRevision.signature="";signedRevision.trustedKey=""}
  contentItem:ScrollView{
   clip:true;contentWidth:availableWidth
   ColumnLayout{
    width:signedRevision.availableWidth
    Label{text:"Use a public key you obtained from its owner another way. A key stored beside the revision proves nothing by itself. Success shows only that this key signed this exact record. It does not show when, or whether newer revisions exist.";wrapMode:Text.Wrap;Layout.fillWidth:true}
    DialogButton{text:"Choose revision…";onClicked:signedRecordPicker.open()}
    Label{text:signedRevision.record.toString();textFormat:Text.PlainText;wrapMode:Text.WrapAnywhere;Layout.fillWidth:true}
    DialogButton{text:"Choose signature…";onClicked:signaturePicker.open()}
    Label{text:signedRevision.signature.toString();textFormat:Text.PlainText;wrapMode:Text.WrapAnywhere;Layout.fillWidth:true}
    DialogButton{text:"Choose trusted public key…";onClicked:trustedKeyPicker.open()}
    Label{text:signedRevision.trustedKey.toString();textFormat:Text.PlainText;wrapMode:Text.WrapAnywhere;Layout.fillWidth:true}
    DialogButton{objectName:"confirmSignedRevision";text:"Verify signature";enabled:signedRevision.record.toString()!==""&&signedRevision.signature.toString()!==""&&signedRevision.trustedKey.toString()!==""&&!controller.busy
     onClicked:{controller.inspectSignedRevision(signedRevision.record,signedRevision.signature,signedRevision.trustedKey);signedRevision.close()}}
   }
  }
 }
 FileDialog{
  id:comparePicker;fileMode:FileDialog.OpenFile;nameFilters:["Revision snapshot (*.gmdrev)"]
  onAccepted:controller.compareRevision(selectedFile)
 }
 FileDialog{
  id:historyDestination;fileMode:FileDialog.SaveFile;nameFilters:["GoreeMark (*.gmd)"];defaultSuffix:"gmd"
  onAccepted:controller.restoreRevision(selectedFile)
 }
 Dialog{
  id:historyDialog;objectName:"historyDialog";title:"Revision history · selected records"
  modal:true;anchors.centerIn:parent;width:Math.min(850,root.width-24);height:Math.min(570,root.height-24)
  closePolicy:controller.busy?Popup.NoAutoClose:Popup.CloseOnEscape|Popup.CloseOnPressOutside
  footer:DialogButtonBox{DialogButton{text:"Close";enabled:!controller.busy;onClicked:historyDialog.close()}}
  onClosed:controller.clearHistory()
  contentItem:ScrollView{
   clip:true;contentWidth:availableWidth
   ColumnLayout{
    width:historyDialog.availableWidth
    Label{text:"Select a plaintext or encrypted revision snapshot. Records are validated but not authenticated unless you verify a signature. No automatic history discovery.";wrapMode:Text.Wrap;Layout.fillWidth:true;textFormat:Text.PlainText}
    DialogButton{text:"Inspect revision…";enabled:!controller.busy;onClicked:historyPicker.open()}
    DialogButton{text:"Inspect encrypted revision…";enabled:!controller.busy;onClicked:encryptedHistoryPicker.open()}
    DialogButton{text:"Verify signed revision…";objectName:"verifySignedRevision";enabled:!controller.busy;onClicked:signedRevision.open()}
    DialogButton{text:"Verify signed history…";objectName:"verifySignedHistory";enabled:!controller.busy;onClicked:signedHistory.open()}
    Label{objectName:"historyStatus";text:controller.historyNotice;wrapMode:Text.Wrap;Layout.fillWidth:true;textFormat:Text.PlainText}
    Label{objectName:"historyDetails";visible:!!controller.history.revision;Layout.fillWidth:true;wrapMode:Text.WrapAnywhere;textFormat:Text.PlainText
     text:controller.history.revision?"Revision: "+controller.history.revision+"\nSignature: "+(controller.history.signature_verified?"verified · signer "+controller.history.signer:"not checked")+"\nDocument ID: "+(controller.history.document_id||"none")+"\nRecorded parent: "+controller.history.parent+"\n"+controller.history.bytes+" bytes · "+controller.history.lines+" lines · "+controller.history.newline:""}
    DialogButton{text:"Compare another revision…";enabled:!!controller.history.revision&&!controller.history.encrypted&&!controller.busy;onClicked:comparePicker.open()}
    DialogButton{text:"Compare encrypted revision…";enabled:!!controller.history.encrypted&&!controller.busy;onClicked:encryptedComparePicker.open()}
    Label{objectName:"historyComparison";visible:!!controller.comparison.right_revision;Layout.fillWidth:true;wrapMode:Text.WrapAnywhere;textFormat:Text.PlainText
     text:controller.comparison.right_revision?(controller.comparison.identical?"Identical source bytes":"Changed line span: "+controller.comparison.left_changed_lines+" → "+controller.comparison.right_changed_lines)+"\nCommon prefix: "+controller.comparison.common_prefix_lines+" · suffix: "+controller.comparison.common_suffix_lines+"\nOther revision: "+controller.comparison.right_revision+"\n"+(controller.comparison.same_recorded_parent?"Same recorded parent":"Different recorded parents")+"\n"+(controller.comparison.same_document===true?"Same document ID (not proof of origin)":controller.comparison.same_document===false?"Different document IDs":"Document match unknown"):""}
    Label{visible:controller.comparison.detail==="summary-only";text:"Change exceeds the visual detail limit; summary only.";wrapMode:Text.Wrap;Layout.fillWidth:true}
    Repeater{
     objectName:"diffRows"
     model:controller.comparison.rows||[]
     delegate:Rectangle{
      required property var modelData
      objectName:"diffRow"
      Layout.fillWidth:true;implicitHeight:diffText.implicitHeight+12
      color:modelData.kind==="added"?"#E2F3E7":modelData.kind==="removed"?"#FCE6E6":"#F1F1F1"
      Label{
       id:diffText;anchors.fill:parent;anchors.margins:6
       objectName:"diffText";textFormat:Text.PlainText;wrapMode:Text.WrapAnywhere;color:"#202020"
       font.family:"monospace"
       text:(modelData.kind==="added"?"+ ":modelData.kind==="removed"?"− ":"  ")+(modelData.left===null?"—":modelData.left)+" | "+(modelData.right===null?"—":modelData.right)+"  "+modelData.text+"  ["+modelData.ending+"]"
      }
     }
    }
    DialogButton{objectName:"exportEncryptedHistory";text:"Export inspected encrypted revision as plaintext…";enabled:!!controller.history.encrypted&&!controller.busy;Layout.fillWidth:true;onClicked:plaintextExportPicker.open()}
    DialogButton{objectName:"restoreHistory";text:"Restore inspected revision as new copy…";enabled:!!controller.history.revision&&!controller.history.encrypted&&!controller.busy;Layout.fillWidth:true;onClicked:historyDestination.open()}
   }
  }
 }
 FileDialog{
  id:checkpointPicker;fileMode:FileDialog.SaveFile;nameFilters:["Recovery copy (*.gmdrecover)"];defaultSuffix:"gmdrecover"
  onAccepted:controller.checkpointUrl(selectedFile)
 }
 FileDialog{
  id:restorePicker;fileMode:FileDialog.OpenFile;nameFilters:["Recovery copy (*.gmdrecover)"]
  onAccepted:{restorePrompt.chosen=selectedFile;restorePrompt.open()}
 }
 Dialog{
  id:restorePrompt;property url chosen;title:"Restore recovery copy?";modal:true;anchors.centerIn:parent;width:Math.min(380,root.width-24)
  standardButtons:Dialog.Ok|Dialog.Cancel
  Label{text:"This replaces the current in-memory draft only. The original document remains unchanged. Save a recovery copy first if you need this draft.";wrapMode:Text.Wrap}
  onAccepted:controller.restoreUrl(chosen)
 }
 FileDialog{
  id:encryptedDestination;fileMode:FileDialog.SaveFile;nameFilters:["Encrypted recovery (*.gmdrecover.age)"];defaultSuffix:"gmdrecover.age"
  onAccepted:{encryptedCopy.chosen=selectedFile;encryptedCopy.open()}
 }
 Dialog{
  id:encryptedCopy;objectName:"encryptedCopyDialog";property url chosen
  title:"Encrypt recovery copy";modal:true;anchors.centerIn:parent;width:Math.min(430,root.width-24)
  standardButtons:Dialog.Cancel
  onClosed:{recipientText.text="";chosen=""}
  ColumnLayout{
   width:parent.width
   Label{text:"Enter independently trusted classic age public recipients, separated by whitespace. No private key is needed to encrypt. Keep an identity able to recover the draft.";wrapMode:Text.Wrap;Layout.fillWidth:true}
   Lines{id:recipientText;objectName:"recoveryRecipients";placeholderText:"age1…";textFormat:TextEdit.PlainText;wrapMode:TextEdit.WrapAnywhere;Layout.fillWidth:true;Layout.preferredHeight:100;Accessible.name:"Trusted public age recipients"}
   DialogButton{objectName:"confirmEncryptedCopy";text:"Encrypt and save new copy";Layout.fillWidth:true;enabled:recipientText.text.trim().length>0&&recipientText.text.length<=1040
    onClicked:{controller.checkpointEncryptedUrl(encryptedCopy.chosen,recipientText.text);encryptedCopy.close()}}
  }
 }
 FileDialog{
  id:encryptedPicker;fileMode:FileDialog.OpenFile;nameFilters:["Encrypted recovery (*.gmdrecover.age)"]
  onAccepted:{encryptedRestore.chosen=selectedFile;encryptedRestore.identity="";encryptedRestore.open()}
 }
 FileDialog{id:identityPicker;title:"Choose private age identity";fileMode:FileDialog.OpenFile;onAccepted:encryptedRestore.identity=selectedFile}
 Dialog{
  id:encryptedRestore;objectName:"encryptedRestoreDialog";property url chosen;property url identity
  title:"Restore encrypted recovery?";modal:true;anchors.centerIn:parent;width:Math.min(430,root.width-24)
  standardButtons:Dialog.Cancel
  onClosed:{chosen="";identity=""}
  ColumnLayout{
   width:parent.width
   Label{text:"Choose a private identity file you control. Restoring replaces only the current in-memory draft, not the original document. Save a recovery copy of the current draft first if needed.";wrapMode:Text.Wrap;Layout.fillWidth:true}
   DialogButton{text:encryptedRestore.identity.toString()?"Identity selected · change":"Choose private identity";Layout.fillWidth:true;onClicked:identityPicker.open()}
   DialogButton{objectName:"confirmEncryptedRestore";text:"Decrypt and restore";Layout.fillWidth:true;enabled:encryptedRestore.identity.toString()!==""
    onClicked:{controller.restoreEncryptedUrl(encryptedRestore.chosen,encryptedRestore.identity);encryptedRestore.close()}}
  }
 }
 FolderDialog{
  id:autoFolder;title:"Choose trusted local recovery directory"
  onAccepted:{autoDialog.chosen=selectedFolder;autoDialog.open()}
 }
 Dialog{
  id:autoDialog;objectName:"autoRecoveryDialog";property url chosen
  title:"Enable automatic encrypted recovery?";modal:true;anchors.centerIn:parent;width:Math.min(430,root.width-24)
  standardButtons:Dialog.Cancel
  onClosed:{autoKeys.text="";chosen=""}
  ColumnLayout{
   width:parent.width
   Label{text:"Only this editing session. Writes encrypted copies of changed, unsaved drafts to the selected directory, up to 16 copies. No overwrite, deletion, or plaintext fallback. Keep an identity able to recover them.";wrapMode:Text.Wrap;Layout.fillWidth:true}
   Lines{id:autoKeys;objectName:"autoRecipients";placeholderText:"Trusted public age recipients";textFormat:TextEdit.PlainText;wrapMode:TextEdit.WrapAnywhere;Layout.fillWidth:true;Layout.preferredHeight:80;Accessible.name:"Trusted public age recipients for automatic recovery"}
   RowLayout{
    Label{text:"Interval (seconds)"}
    SpinBox{id:autoSeconds;objectName:"autoSeconds";from:10;to:300;value:60;stepSize:10;editable:true;Accessible.name:"Automatic recovery interval in seconds"}
   }
   DialogButton{objectName:"confirmAutoRecovery";text:"Enable for this session";Layout.fillWidth:true;enabled:autoKeys.text.trim().length>0&&autoKeys.text.length<=1040
    onClicked:{controller.enableAutomatic(autoDialog.chosen,autoKeys.text,autoSeconds.value);autoDialog.close()}}
  }
 }
 // Commands. The toolbar and the menu share them, so both are always on or off together.
 readonly property bool open:controller.openedSource&&!controller.busy
 Action{id:undoAction;objectName:"undo";text:"Undo";enabled:source.canUndo&&!controller.locked;onTriggered:source.undo()}
 Action{id:redoAction;objectName:"redo";text:"Redo";enabled:source.canRedo&&!controller.locked;onTriggered:source.redo()}
 Action{id:saveAction;objectName:"save";text:controller.unsavedNew?"Save…":"Save copy…";shortcut:StandardKey.Save;enabled:controller.valid;onTriggered:destination.open()}
 Action{id:identityAction;objectName:"documentIdentity";text:"Document ID…";enabled:!controller.unsavedNew&&root.open;onTriggered:identityDialog.open()}
 Action{id:replaceAction;objectName:"guardedSave";text:"Replace original (experimental)…";enabled:!controller.unsavedNew&&controller.valid&&controller.dirty;onTriggered:guardedSave.open()}
 Action{id:revisionAction;objectName:"revisionSnapshot";text:"Save a revision…";enabled:!controller.unsavedNew&&controller.valid;onTriggered:snapshotPicker.open()}
 Action{id:encryptedRevisionAction;objectName:"encryptedRevision";text:"Save an encrypted revision…";enabled:!controller.unsavedNew&&controller.valid;onTriggered:encryptedSnapshotPicker.open()}
 Action{id:historyAction;objectName:"revisionHistory";text:"Revision history…";enabled:root.open;onTriggered:historyDialog.open()}
 Action{id:catalogAction;objectName:"revisionCatalogs";text:"Revision catalogs…";enabled:root.open;onTriggered:catalogDialog.open()}
 Action{id:recoveryAction;objectName:"plainRecovery";text:"Save a recovery copy, not encrypted…";enabled:root.open&&controller.dirty;onTriggered:checkpointPicker.open()}
 Action{id:restoreAction;objectName:"restorePlain";text:"Restore a recovery copy…";enabled:root.open;onTriggered:restorePicker.open()}
 Action{id:encryptedRecoveryAction;objectName:"encryptedRecovery";text:"Save an encrypted recovery copy…";enabled:root.open&&controller.dirty;onTriggered:encryptedDestination.open()}
 Action{id:restoreEncryptedAction;objectName:"restoreEncrypted";text:"Restore an encrypted recovery copy…";enabled:root.open;onTriggered:encryptedPicker.open()}
 Action{id:automaticAction;objectName:"automaticRecovery";text:controller.automaticEnabled?"Stop automatic recovery":"Automatic recovery…";enabled:root.open&&!controller.replacementUncertain
  onTriggered:{if(controller.automaticEnabled)controller.disableAutomatic();else autoFolder.open()}}
 Action{id:interruptedAction;objectName:"transactionRecovery";text:"Check an interrupted save…";enabled:root.open;onTriggered:transactionDialog.open()}
 Shortcut{sequences:["F10"];onActivated:more.popup(moreButton,0,moreButton.height)}
 Shortcut{sequences:["Ctrl+1"];onActivated:root.wanted="write"}
 Shortcut{sequences:["Ctrl+2"];enabled:root.wide;onActivated:root.wanted="both"}
 Shortcut{sequences:["Ctrl+3"];onActivated:root.wanted="read"}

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
 // What the person asked for. A narrow window has no room for both.
 property string wanted:"both"
 readonly property string mode:wide||wanted!=="both"?wanted:"write"
 readonly property string fileName:controller.unsavedNew?"New document":controller.documentPath.slice(controller.documentPath.lastIndexOf("/")+1)
 readonly property string folder:controller.unsavedNew?"":controller.documentPath.slice(0,controller.documentPath.lastIndexOf("/"))

 component Lines:TextArea{background:Rectangle{color:root.canvas;border.color:root.soft;radius:4}}
 // A command that is off looks off.
 component DialogButton:Button{opacity:enabled?1:.45}
 component BarButton:Button{
  id:barButton
  property bool primary:false
  property bool chosen:false
  implicitHeight:40;leftPadding:14;rightPadding:14;font.pixelSize:15
  contentItem:Label{text:barButton.text;font:barButton.font;color:barButton.primary?root.canvas:barButton.chosen?root.accent:root.ink;opacity:barButton.enabled?1:.45;horizontalAlignment:Text.AlignHCenter;verticalAlignment:Text.AlignVCenter;elide:Text.ElideRight}
  background:Rectangle{
   radius:6;color:barButton.primary?(barButton.down?Qt.darker(root.accent,1.15):root.accent):barButton.chosen||barButton.down?root.tint:barButton.hovered?root.line:"transparent"
   opacity:barButton.primary&&!barButton.enabled?.45:1
   Rectangle{visible:barButton.visualFocus;anchors.fill:parent;anchors.margins:-2;color:"transparent";radius:8;border.width:2;border.color:root.accent}
  }
 }
 component Views:Row{
  spacing:2
  Accessible.role:Accessible.PageTabList;Accessible.name:"View"
  BarButton{text:"Write";chosen:root.mode==="write";onClicked:root.wanted="write";Accessible.checkable:true;Accessible.checked:chosen}
  BarButton{visible:root.wide;text:"Both";chosen:root.mode==="both";onClicked:root.wanted="both";Accessible.checkable:true;Accessible.checked:chosen}
  BarButton{text:"Read";chosen:root.mode==="read";onClicked:root.wanted="read";Accessible.checkable:true;Accessible.checked:chosen}
 }
 component Group:MenuItem{
  id:group;enabled:false;implicitHeight:34;leftPadding:16;rightPadding:16
  contentItem:Label{text:group.text;font.pixelSize:13;font.weight:Font.DemiBold;color:root.accent;verticalAlignment:Text.AlignBottom}
 }
 component Entry:MenuItem{
  id:entry
  implicitHeight:visible?40:0;leftPadding:16;rightPadding:16
  contentItem:Label{text:entry.text;font.pixelSize:15;color:root.ink;opacity:entry.enabled?1:.45;elide:Text.ElideRight;verticalAlignment:Text.AlignVCenter}
 }
 Menu{
  id:more;objectName:"moreMenu"
  width:Math.min(340,root.width-16);height:Math.min(implicitHeight,root.height-56);margins:8;topPadding:6;bottomPadding:6
  background:Rectangle{color:root.dark?root.bar:root.canvas;border.color:root.line;radius:8}
  Entry{action:undoAction;visible:!root.wide}
  Entry{action:redoAction;visible:!root.wide}
  Group{text:"This document"}
  Entry{action:identityAction}
  Entry{action:replaceAction}
  Group{text:"Earlier versions"}
  Entry{action:historyAction}
  Entry{action:revisionAction}
  Entry{action:encryptedRevisionAction}
  Entry{action:catalogAction}
  Group{text:"Recovery"}
  Entry{action:recoveryAction}
  Entry{action:restoreAction}
  Entry{action:encryptedRecoveryAction}
  Entry{action:restoreEncryptedAction}
  Entry{action:automaticAction}
  Entry{action:interruptedAction}
 }
 // The last valid text stays in the preview while a newer one is checked. A refused text has no preview.
 QtObject{
  id:shown;objectName:"previewState"
  property var documentModel:({})
  readonly property string trust:controller.valid?controller.trust:documentModel.blocks?"Updating the preview…":controller.error?"No preview. The text needs a correction first.":"Opening…"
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
      Label{objectName:"documentName";text:root.fileName;font.pixelSize:16;font.weight:Font.DemiBold;color:root.ink;elide:Text.ElideMiddle;Layout.fillWidth:true;textFormat:Text.PlainText
       Accessible.name:controller.unsavedNew?text:"Editing "+controller.documentPath
       HoverHandler{id:nameHover}
       ToolTip.visible:nameHover.hovered&&root.folder!=="";ToolTip.text:controller.documentPath;ToolTip.delay:500}
      Label{objectName:"documentState";text:(controller.dirty?"Unsaved changes":controller.unsavedNew?"Not saved yet":"No changes")+(root.wide&&root.folder!==""?" · "+root.folder:"");font.pixelSize:13;color:root.soft;elide:Text.ElideMiddle;Layout.fillWidth:true;textFormat:Text.PlainText}
     }
     BarButton{visible:root.wide;action:undoAction}
     BarButton{visible:root.wide;action:redoAction}
     Rectangle{visible:root.wide;implicitWidth:1;implicitHeight:24;color:root.line;Layout.leftMargin:4;Layout.rightMargin:4}
     Views{visible:root.wide}
     Rectangle{visible:root.wide;implicitWidth:1;implicitHeight:24;color:root.line;Layout.leftMargin:4;Layout.rightMargin:4}
     BarButton{objectName:"saveButton";action:saveAction;primary:true}
     BarButton{id:moreButton;objectName:"more";text:"More";Accessible.name:"More commands";onClicked:more.popup(moreButton,0,moreButton.height)}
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
    objectName:"writing";visible:root.mode!=="read"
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
    objectName:"preview";visible:root.mode!=="write"
    Layout.fillWidth:true;Layout.fillHeight:true;Layout.preferredWidth:1;Layout.preferredHeight:1
    controller:shown
    dark:root.dark
   }
  }
  Rectangle{Layout.fillWidth:true;implicitHeight:1;color:root.line}
  Rectangle{
   Layout.fillWidth:true;implicitHeight:notes.implicitHeight+14;color:controller.error?root.tint:root.bar
   ColumnLayout{
    id:notes;spacing:2
    anchors{left:parent.left;right:parent.right;verticalCenter:parent.verticalCenter;leftMargin:12;rightMargin:12}
    Label{visible:controller.automaticNotice!=="";text:controller.automaticNotice;Layout.fillWidth:true;wrapMode:Text.Wrap;textFormat:Text.PlainText;font.pixelSize:14;color:root.soft}
    Label{visible:controller.recoveryNotice!==""&&controller.recoveryNotice!==controller.status;text:controller.recoveryNotice;Layout.fillWidth:true;wrapMode:Text.Wrap;textFormat:Text.PlainText;font.pixelSize:14;color:root.soft}
    RowLayout{
     Layout.fillWidth:true;spacing:12
     Label{objectName:"status";text:controller.error?"Problem: "+controller.error:controller.status;wrapMode:Text.Wrap;Layout.fillWidth:true;font.pixelSize:14;color:controller.error?root.ink:root.soft;textFormat:Text.PlainText;Accessible.role:Accessible.StatusBar;Accessible.name:text}
     Label{visible:controller.openedSource&&controller.newline==="CRLF";text:"Windows line endings";font.pixelSize:14;color:root.soft}
    }
   }
  }
 }
}
