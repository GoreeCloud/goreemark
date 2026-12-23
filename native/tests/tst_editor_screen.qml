import QtQuick
import QtQuick.Controls
import QtTest
import "../qml"
Item{
 width:300;height:200
 Component{id:editorWindow;EditorMain{}}
 TestCase{
  name:"EditorScreen";when:windowShown
  property var launcher:null
  property var window:null
  readonly property var commands:["documentIdentity","guardedSave","revisionHistory","revisionSnapshot","encryptedRevision","revisionCatalogs","plainRecovery","restorePlain","encryptedRecovery","restoreEncrypted","automaticRecovery","transactionRecovery"]
  function init(){failOnWarning(/.*/)}
  function cleanup(){if(window){window.discardApproved=true;window.close();window.destroy();window=null}wait(0);if(launcher){launcher.destroy();launcher=null}}
  function show(engine,file,properties){
   launcher=setup.launcher(true,engine);if(file)launcher.open(fixtures+file);else launcher.createNew()
   window=editorWindow.createObject(null,Object.assign({launcher:launcher},properties||{}));verify(window)
   tryVerify(()=>launcher.controller!==null&&launcher.controller.valid,10000)
   window.requestActivate();tryVerify(()=>window.active);waitForRendering(window.contentItem)
   return launcher.controller
  }
  function item(name){const found=findChild(window,name);verify(found!==null,name);return found}
  function luminance(c){const f=v=>v<=.03928?v/12.92:Math.pow((v+.055)/1.055,2.4);return .2126*f(c.r)+.7152*f(c.g)+.0722*f(c.b)}
  function contrast(a,b){const x=luminance(a),y=luminance(b);return (Math.max(x,y)+.05)/(Math.min(x,y)+.05)}
  function picture(name){if(evidenceDirectory==="")return;wait(150);grabImage(window.contentItem).save(evidenceDirectory+"/"+name+".png")}
  function all(root,test,found){
   found=found||[];if(!root)return found
   if(root.visible!==false&&test(root))found.push(root)
   for(let i=0;root.children&&i<root.children.length;++i)if(root.children[i].visible)all(root.children[i],test,found)
   return found
  }
  function test_space_data(){return [
   {tag:"normal",width:1100,height:780,share:.8},{tag:"small",width:760,height:520,share:.75},{tag:"narrow",width:360,height:640,share:.7},{tag:"smallest",width:320,height:420,share:.6}]}
  function test_space(row){
   show(enginePath,"good.gmd",{width:row.width,height:row.height})
   tryCompare(window.contentItem,"width",row.width)
   tryVerify(()=>item("writing").height>=row.height*row.share,2000,"writing "+item("writing").height+" of "+row.height)
   // Every button lies inside the window with its whole label.
   const buttons=all(window.contentItem,x=>typeof x.clicked==="function");verify(buttons.length>=4)
   for(const b of buttons){const x=b.mapToItem(window.contentItem,0,0).x;verify(x>=0&&x+b.width<=row.width+.5,b.text+" "+x+" "+b.width);verify(b.width+.5>=b.implicitWidth,b.text);verify(b.height>=40)}
   compare(item("preview").visible,row.width>=720);picture("editor-"+row.tag)
  }
  function test_views(){
   show(enginePath,"good.gmd")
   keyClick("1",Qt.ControlModifier);tryVerify(()=>!item("preview").visible);verify(item("writing").visible)
   keyClick("3",Qt.ControlModifier);tryVerify(()=>item("preview").visible&&!item("writing").visible)
   keyClick("2",Qt.ControlModifier);tryVerify(()=>item("preview").visible&&item("writing").visible)
   window.width=360;tryVerify(()=>!item("preview").visible);keyClick("2",Qt.ControlModifier);verify(!item("preview").visible)
   keyClick("3",Qt.ControlModifier);tryVerify(()=>item("preview").visible&&!item("writing").visible);picture("editor-narrow-read")
   window.width=1100;tryVerify(()=>item("preview").visible)
  }
  function test_menu_data(){return [{tag:"wide",width:1100},{tag:"narrow",width:360}]}
  function test_menu(row){
   const made=show(enginePath,"good.gmd",{width:row.width});const menu=item("moreMenu")
   keyClick(Qt.Key_F10);tryVerify(()=>menu.opened)
   // Every command is in the menu once, and the keyboard reaches each one that is on.
   const listed=[];for(let i=0;i<menu.count;++i){const a=menu.itemAt(i).action;if(a&&menu.itemAt(i).visible)listed.push(a.objectName)}
   compare(listed.slice().sort().join(),commands.concat(row.width<720?["undo","redo"]:[]).sort().join())
   const reached=[];for(let i=0;i<menu.count+2;++i){keyClick(Qt.Key_Down);const at=menu.itemAt(menu.currentIndex);if(at&&at.action&&!reached.includes(at.action.objectName))reached.push(at.action.objectName)}
   for(const name of listed)if(item(name).enabled)verify(reached.includes(name),name+" of "+reached)
   verify(menu.width<=row.width);picture("editor-menu-"+row.tag)
   keyClick(Qt.Key_Escape);tryVerify(()=>!menu.visible)
   // A command starts from the keyboard alone.
   keyClick(Qt.Key_F10);tryVerify(()=>menu.opened)
   for(let i=0;i<menu.count&&menu.itemAt(menu.currentIndex)?.action?.objectName!=="revisionHistory";++i)keyClick(Qt.Key_Down)
   keyClick(Qt.Key_Return);tryVerify(()=>item("historyDialog").opened);item("historyDialog").close()
  }
  // Letters typed while the engine checks an earlier draft are kept and checked afterwards.
  function test_typingWhileChecking(){
   const made=show(slowEnginePath,"");const source=item("source")
   keyClick(Qt.Key_A);tryVerify(()=>made.busy,5000);verify(!made.locked);verify(!source.readOnly)
   keyClick(Qt.Key_B);keyClick(Qt.Key_C);compare(source.text,"<!-- goreemark:0.1 -->\n# abc\n")
   tryVerify(()=>made.valid,10000);compare(made.documentModel.blocks[0].text,"abc")
   // Other work, such as saving, still holds the text still.
   made.saveUrl(fixtures+"typed.gmd");verify(made.locked);verify(source.readOnly)
   keyClick(Qt.Key_X);tryVerify(()=>!made.busy,5000);compare(source.text,"<!-- goreemark:0.1 -->\n# abc\n");verify(!made.dirty)
  }
  function test_preview(){
   const made=show(slowEnginePath,"good.gmd");const state=item("previewState"),source=item("source")
   compare(state.documentModel.blocks[0].text,"Start")
   source.insert(source.length,"\nMore\n");verify(!made.documentModel.blocks)
   compare(state.documentModel.blocks[0].text,"Start");compare(state.trust,"Updating the preview…")
   tryVerify(()=>made.valid,10000);compare(state.documentModel.blocks.length,3);verify(state.trust.startsWith("Validated"))
   source.insert(0,"broken ");tryVerify(()=>made.error!==""&&!made.busy,10000)
   verify(!state.documentModel.blocks);verify(state.trust.startsWith("No preview"));verify(item("status").text.startsWith("Problem: "));picture("editor-problem-text")
  }
  function test_colors_data(){return [{tag:"light",dark:false},{tag:"dark",dark:true}]}
  function test_colors(row){
   const made=show(enginePath,"good.gmd",{dark:row.dark});const view=item("source").parent
   const editor=(()=>{let x=item("writing");while(x&&x.accent===undefined)x=x.parent;return x})();verify(editor)
   for(const pair of [[editor.ink,editor.canvas,7],[editor.ink,editor.bar,7],[editor.soft,editor.bar,4.5],[editor.ink,editor.tint,7],[editor.accent,editor.tint,4.5],[editor.canvas,editor.accent,4.5],[editor.accent,window.palette.window,4.5]])
    verify(contrast(pair[0],pair[1])>=pair[2],pair[0]+" on "+pair[1]+" "+contrast(pair[0],pair[1]))
   picture("editor-"+row.tag)
   // Every dialog uses the same colors.
   const p=window.palette;verify(contrast(p.buttonText,p.button)>=7);verify(contrast(p.text,p.base)>=7);verify(contrast(p.placeholderText,p.base)>=4.5)
   for(const name of ["guardedSaveDialog","identityDialog","historyDialog","catalogDialog","transactionDialog","encryptedCopyDialog","encryptedRestoreDialog","autoRecoveryDialog","signedHistory","closePrompt"]){
    const dialog=item(name);dialog.open();tryVerify(()=>dialog.opened)
    const labels=all(dialog.contentItem,x=>x instanceof Label&&x.text!==""&&x.enabled);verify(labels.length>0,name)
    for(const label of labels)verify(contrast(label.color,p.window)>=4.5||contrast(label.color,p.button)>=4.5,name+": "+label.text+" "+label.color)
    for(const b of all(dialog.contentItem,x=>typeof x.clicked==="function"&&x.text!==""&&x.checkable===false))compare(b.opacity<1,!b.enabled,name+": "+b.text)
    picture("dialog-"+row.tag+"-"+name);dialog.close();tryVerify(()=>!dialog.visible)
   }
  }
 }
}
