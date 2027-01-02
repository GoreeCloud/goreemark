import QtQuick
import QtTest
import "../qml"
Item{
 width:760;height:640
 Component{id:editorWindow;EditorMain{}}
 Component{id:startView;StartView{
  anchors.fill:parent;heading:"GoreeMark Viewer"
  explanation:"Read .gmd documents and .gmdx packages. They stay on this computer and are never changed."
  filters:["GoreeMark (*.gmd *.gmdx)"]
 }}
 TestCase{
  id:test;name:"Start";when:windowShown
  function init(){failOnWarning(/.*/)}
  function luminance(c){const f=v=>v<=.03928?v/12.92:Math.pow((v+.055)/1.055,2.4);return .2126*f(c.r)+.7152*f(c.g)+.0722*f(c.b)}
  function contrast(a,b){const x=luminance(a),y=luminance(b);return (Math.max(x,y)+.05)/(Math.min(x,y)+.05)}
  function settled(launcher){tryVerify(()=>!launcher.busy,10000)}
  function picture(item,name){
   if(evidenceDirectory==="")return
   wait(100);grabImage(item).save(evidenceDirectory+"/"+name+".png")
  }
  function test_identity(){
   compare(setup.windowIconColor(6,64),"#c8321f")
   compare(setup.windowIconColor(64,30),"#ffffff")
   compare(setup.desktopEntry(),"com.goreecloud.goreemark.editor")
  }
  // Where the larger text comes from when the desktop has no setting of its own, and where Qt does it already.
  function test_largerFont(){
   verify(setup.passedOn("xcb"));verify(!setup.passedOn("wayland"));verify(!setup.passedOn(""))
   compare(setup.share(11,"ubuntu:GNOME"),1);compare(setup.share(10,"KDE"),1);compare(setup.share(15,"KDE"),1.5);compare(setup.share(15,"kde"),1.5);compare(setup.share(22,""),2)
   compare(setup.share(9,"KDE"),1);compare(setup.share(-1,"GNOME"),1);compare(setup.share(0,""),1)
  }
  function test_opens_data(){return [
   {tag:"viewer document",editor:false,file:"good.gmd"},{tag:"viewer package",editor:false,file:"good.gmdx"},
   {tag:"capital letters",editor:false,file:"CAPS.GMD"},{tag:"editor document",editor:true,file:"good.gmd"}]}
  function test_opens(row){
   const launcher=setup.launcher(row.editor,enginePath)
   launcher.open(fixtures+row.file);verify(launcher.busy);verify(!launcher.controller)
   settled(launcher);compare(launcher.problem,"");verify(launcher.controller!==null)
   verify(launcher.controller.documentModel.blocks.length>0)
   // One window holds one document.
   const first=launcher.controller;launcher.open(fixtures+"other.gmd");compare(launcher.controller,first);verify(!launcher.busy)
   launcher.destroy()
  }
  function test_refuses_data(){return [
   {tag:"damaged",editor:false,file:"bad.gmd",says:"could not be opened"},
   {tag:"damaged in editor",editor:true,file:"bad.gmd",says:"could not be opened"},
   {tag:"damaged package",editor:false,file:"bad.gmdx",says:"could not be opened"},
   {tag:"mixed line endings in editor",editor:true,file:"mixed.gmd",says:"could not be opened"},
   {tag:"link",editor:false,file:"link.gmd",says:"is a link"},
   {tag:"missing",editor:false,file:"none.gmd",says:"is not there"},
   {tag:"folder",editor:false,file:"folder.gmd",says:"is not a file"},
   {tag:"encrypted",editor:false,file:"locked.gmdx.age",says:"is encrypted"},
   {tag:"package in editor",editor:true,file:"good.gmdx",says:"cannot be opened here"},
   {tag:"other format",editor:false,file:"note.md",says:"cannot be opened here"}]}
  function test_refuses(row){
   const launcher=setup.launcher(row.editor,enginePath)
   launcher.open(fixtures+row.file);settled(launcher)
   verify(launcher.problem.includes(row.says),launcher.problem);verify(launcher.problem.includes(row.file));verify(!launcher.controller)
   // The person can choose another file, and the old message goes away.
   launcher.open(fixtures+"good.gmd");settled(launcher)
   compare(launcher.problem,"");verify(launcher.controller!==null)
   launcher.destroy()
  }
  function test_remote_and_missing_engine(){
   const launcher=setup.launcher(false,enginePath)
   for(const url of ["https://example.com/a.gmd","file://server/a.gmd",""]){launcher.open(url);verify(!launcher.busy);verify(!launcher.controller);verify(launcher.problem!=="")}
   launcher.destroy()
   const alone=setup.launcher(false,enginePath+"-missing")
   alone.open(fixtures+"good.gmd");verify(!alone.busy);verify(alone.problem.includes("engine is missing"));alone.destroy()
  }
  function test_editorWindow(){
   const launcher=setup.launcher(true,enginePath)
   const window=editorWindow.createObject(null,{launcher:launcher});verify(window)
   tryVerify(()=>findChild(window.contentItem,"startOpen")!==null)
   compare(window.title,"GoreeMark Editor")
   tryCompare(findChild(window.contentItem,"startIcon"),"status",Image.Ready)
   launcher.open(fixtures+"bad.gmd");settled(launcher)
   verify(findChild(window.contentItem,"startProblem").visible);picture(window.contentItem,"editor-problem")
   launcher.open(fixtures+"good.gmd")
   tryVerify(()=>findChild(window.contentItem,"source")!==null,10000)
   verify(findChild(window.contentItem,"source").text.includes("# Start"))
   tryVerify(()=>launcher.controller.valid);compare(findChild(window.contentItem,"startOpen"),null)
   // The unsaved-changes question still protects a document opened this way.
   findChild(window.contentItem,"source").text+="\nMore\n";tryVerify(()=>launcher.controller.dirty)
   window.close();verify(window.visible);tryVerify(()=>launcher.controller.valid)
   window.discardApproved=true;window.close();verify(!window.visible)
   window.destroy();wait(0);launcher.destroy()
  }
  function test_newDocument(){
   const launcher=setup.launcher(true,enginePath);verify(launcher.canCreate)
   const window=editorWindow.createObject(null,{launcher:launcher});verify(window)
   const root=window.contentItem
   tryVerify(()=>findChild(root,"startNew")!==null);verify(findChild(root,"startNew").visible)
   window.requestActivate();tryVerify(()=>window.active)
   findChild(root,"startNew").forceActiveFocus();keyClick(Qt.Key_Return)
   tryVerify(()=>findChild(root,"source")!==null,10000)
   const made=launcher.controller,source=findChild(root,"source")
   tryVerify(()=>made.valid);verify(made.unsavedNew);verify(!made.dirty);compare(made.documentPath,"")
   compare(findChild(root,"documentName").text,"New document");compare(findChild(root,"documentState").text,"Not saved yet");compare(findChild(window,"save").text,"Save")
   compare(source.selectedText,"Untitled")
   // Nothing that needs an original file is offered or accepted.
   for(const name of ["confirmIdentity","revisionSnapshot","encryptedRevision","saveCopy"])verify(!findChild(window,name).enabled,name)
   made.snapshotUrl(fixtures+"new.gmdrev");compare(made.error,"Save the document first.");made.saveIdentityCopy(fixtures+"new-id.gmd","assign");compare(made.error,"Save the document first.")
   // Typing replaces the placeholder title.
   for(const key of [Qt.Key_M,Qt.Key_I,Qt.Key_L,Qt.Key_K])keyClick(key)
   compare(source.text,"<!-- goreemark:0.1 -->\n# milk\n");tryVerify(()=>made.valid&&made.dirty,10000)
   compare(made.documentModel.blocks[0].text,"milk");picture(root,"editor-new")
   // Closing asks first, because the text exists nowhere else.
   window.close();verify(window.visible);tryVerify(()=>findChild(window,"closePrompt").visible);findChild(window,"closePrompt").close()
   // An existing name is refused, and the draft stays ready for another one.
   made.saveUrl(fixtures+"other.gmd");verify(made.error.includes("“other.gmd” already exists"),made.error);verify(made.valid);verify(made.unsavedNew)
   made.saveUrl(fixtures+"link.gmd");verify(made.error.includes("already exists"));verify(made.unsavedNew)
   made.saveUrl(fixtures+"none/created.gmd");tryVerify(()=>!made.busy);verify(made.error.includes("Your text is still here"));verify(made.unsavedNew);verify(made.dirty)
   source.insert(source.length,"\nBread\n");tryVerify(()=>made.valid,10000)
   const place=source.text.indexOf("milk")+4;source.cursorPosition=place
   made.saveUrl(fixtures+"created.gmd");tryVerify(()=>!made.unsavedNew,10000)
   verify(made.valid);verify(!made.dirty);compare(made.status,"Saved.")
   // Writing goes on in the same place, and Undo still works.
   wait(50);compare(source.cursorPosition,place);verify(source.canUndo)
   compare(findChild(root,"documentName").text,"created.gmd");verify(findChild(root,"documentName").Accessible.name.endsWith("/created.gmd"));verify(findChild(root,"documentState").text.startsWith("Saved at "));compare(findChild(window,"save").text,"Save")
   verify(findChild(window,"confirmIdentity").enabled)
   // From here it is an ordinary document: later edits are checked against the saved file.
   source.insert(source.length,"Eggs\n");tryVerify(()=>made.valid&&made.dirty,10000)
   made.saveUrl(fixtures+"created-copy.gmd");tryVerify(()=>made.documentPath.endsWith("created-copy.gmd"),10000)
   window.close();verify(!window.visible);window.destroy();wait(0);launcher.destroy()
  }
  function test_newDocumentUntouched(){
   const launcher=setup.launcher(true,enginePath);launcher.createNew();settled(launcher)
   const window=editorWindow.createObject(null,{launcher:launcher});tryVerify(()=>launcher.controller.valid)
   window.close();verify(!window.visible);window.destroy();wait(0);launcher.destroy()
  }
  function test_newDocumentRefused(){
   const viewer=setup.launcher(false,enginePath);verify(!viewer.canCreate);viewer.createNew();verify(!viewer.busy);verify(!viewer.controller);viewer.destroy()
   const alone=setup.launcher(true,enginePath+"-missing");alone.createNew();verify(!alone.busy);verify(alone.problem.includes("engine is missing"));alone.destroy()
   const broken=setup.launcher(true,"/bin/false");broken.createNew();settled(broken);verify(broken.problem.includes("could not be started"));verify(!broken.controller);broken.destroy()
  }
  function test_closesBeforeOpening(){
   const launcher=setup.launcher(true,enginePath)
   const window=editorWindow.createObject(null,{launcher:launcher});window.close();verify(!window.visible);window.destroy();wait(0);launcher.destroy()
  }
  function test_look_data(){return [
   {tag:"light",dark:false,width:760,height:640},{tag:"dark",dark:true,width:760,height:640},
   {tag:"light-narrow",dark:false,width:320,height:360},{tag:"dark-narrow",dark:true,width:320,height:360},
   {tag:"wide-letters",dark:false,width:320,height:360,spacing:1.6},
   {tag:"larger",dark:false,width:760,height:640,editor:true,text:1.25},{tag:"large",dark:true,width:760,height:640,editor:true,text:2},
   {tag:"large-narrow",dark:false,width:320,height:360,editor:true,text:2},{tag:"large-viewer",dark:true,width:320,height:360,text:2},
   {tag:"editor-narrow",dark:false,width:320,height:360,editor:true},{tag:"editor-wide-letters",dark:false,width:320,height:360,editor:true,spacing:1.6}]}
  function test_look(row){
   const launcher=setup.launcher(!!row.editor,enginePath)
   const host=Qt.createQmlObject("import QtQuick;Item{width:"+row.width+";height:"+row.height+"}",test.parent)
   const view=startView.createObject(host,{launcher:launcher,dark:row.dark,textSize:row.text||1});verify(view)
   if(row.text){compare(view.zoom,Math.min(row.text,row.width/213,row.height/320));verify(view.zoom>1.1);compare(findChild(view,"startExplanation").font.pixelSize,Math.round(16*view.zoom));for(const name of ["startOpen","startNew"]){const b=findChild(view,name);if(b.visible)verify(!b.contentItem.truncated,b.text)}}
   for(const color of [view.ink,view.soft,view.problem,view.accent])verify(contrast(color,view.canvas)>=4.5)
   if(row.spacing)for(const name of ["startHeading","startExplanation","startProblem","startOpen","startNew"])findChild(view,name).font.letterSpacing=row.spacing
   const button=findChild(view,"startOpen");verify(button.height>=44);verify(button.Accessible.name!==""||button.text!=="")
   launcher.open(fixtures+"bad.gmd");settled(launcher)
   function inside(names){
    for(const name of names){
     const item=findChild(view,name),at=item.mapToItem(view,0,0);verify(item.visible,name)
     verify(at.x>=0&&at.x+item.width<=view.width+.5&&at.y>=0&&at.y+item.height<=view.height-(row.text?view.padding:0)+.5,name)
    }
   }
   const actions=row.editor?["startOpen","startNew"]:["startOpen"];compare(findChild(view,"startNew").visible,!!row.editor)
   waitForRendering(view);inside(["startIcon","startHeading","startProblem"].concat(actions));verify(!findChild(view,"startExplanation").visible)
   picture(host,"start-"+row.tag+"-problem")
   launcher.dismiss();waitForRendering(view);inside(["startIcon","startHeading","startExplanation"].concat(actions));verify(!findChild(view,"startProblem").visible)
   picture(host,"start-"+row.tag)
   view.destroy();host.destroy();wait(0);launcher.destroy()
  }
 }
}
