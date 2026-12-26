import QtQuick
import QtTest
import "../qml"
Item{
 width:1100;height:780;id:view
 Component{id:editorWindow;EditorMain{controller:editorController}}
 TestCase{
  name:"AutomaticRecovery";when:windowShown
  function idle(){tryVerify(()=>!editorController.busy,10000)}
  function test_opt_in(){
   failOnWarning(/.*/)
   tryVerify(()=>editorController.valid,10000)
   let window=createTemporaryObject(editorWindow,view)
   verify(window!==null)
   let source=findChild(window,"source")
   verify(!editorController.automaticEnabled)
   source.insert(source.length,"\nfirst draft")
   tryVerify(()=>editorController.valid,10000)
   verify(checkpointTest.pulseCheckpoint())
   compare(editorController.automaticCount,0)
   editorController.enableAutomatic("https://example.invalid",GMD_RECIPIENT,10)
   verify(!editorController.automaticEnabled)
   let dialog=findChild(window,"recoveryPanel")
   dialog.chosen="file://"+autoDirectory
   dialog.open();tryVerify(()=>dialog.visible)
   let toggle=findChild(dialog,"automaticRecovery"),ask=findChild(window,"autoKeysAsk")
   verify(!toggle.enabled&&!toggle.on)
   ask.open();tryVerify(()=>ask.opened);verify(!findChild(ask,"confirmAutoKeys").enabled)
   findChild(ask,"autoRecipients").text=GMD_RECIPIENT;findChild(ask,"confirmAutoKeys").clicked();tryVerify(()=>!ask.visible)
   compare(dialog.keys,GMD_RECIPIENT);dialog.seconds=10
   verify(toggle.enabled);toggle.clicked()
   verify(toggle.on)
   verify(editorController.automaticEnabled)
   compare(editorController.automaticCount,0)
   // Real timer, not a simulated tick, for first copy.
   tryVerify(()=>editorController.automaticCount===1&&!editorController.busy,15000)
   verify(editorController.dirty)
   verify(checkpointTest.pulseCheckpoint())
   compare(editorController.automaticCount,1)
   verify(!editorController.busy)
   // Exercise subsequent scheduling deterministically through test-only pulses.
   for(let i=2;i<=16;i++){
    source.insert(source.length,"\ncheckpoint "+i)
    verify(checkpointTest.pulseCheckpoint())
    tryVerify(()=>editorController.automaticCount===i&&!editorController.busy,10000)
    tryVerify(()=>editorController.valid,10000)
   }
   verify(!editorController.automaticEnabled)
   verify(editorController.automaticNotice.includes("stopped after 16"))
   source.insert(source.length,"\nnot checkpointed")
   verify(checkpointTest.pulseCheckpoint())
   compare(editorController.automaticCount,16)
   tryVerify(()=>editorController.valid,10000)
   // User can explicitly re-enable and stop without deleting old copies.
   editorController.enableAutomatic("file://"+autoDirectory,GMD_RECIPIENT,60)
   verify(editorController.automaticEnabled)
   findChild(window,"automaticRecovery").clicked()
   verify(!editorController.automaticEnabled)
   verify(checkpointTest.pulseCheckpoint())
   compare(editorController.automaticCount,0)
   // Structurally plausible but invalid checksum: engine denies and stops.
   let bad=GMD_RECIPIENT.slice(0,-1)+(GMD_RECIPIENT.endsWith("q")?"p":"q")
   editorController.enableAutomatic("file://"+autoFailureDirectory,bad,60)
   verify(editorController.automaticEnabled)
   let draft=source.text
   verify(checkpointTest.pulseCheckpoint())
   tryVerify(()=>!editorController.automaticEnabled&&!editorController.busy,10000)
   compare(editorController.automaticCount,0)
   compare(source.text,draft)
   verify(editorController.dirty)
   verify(editorController.valid)
   verify(editorController.automaticNotice.includes("not confirmed"))
   verify(checkpointTest.pulseCheckpoint())
   compare(editorController.automaticCount,0)
  }
 }
}
