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
  readonly property var commands:["saveCopy","revisionHistory","recovery","documentIdentity"]
  readonly property var questions:["changedAsk","unfinishedAsk","deleteEarlierAsk","snapshotConfirm","encryptedSnapshot","protectedAction","signedRevision","catalogKeys","autoKeysAsk","encryptedCopyDialog","restorePrompt","encryptedRestoreDialog","transactionConfirm","closePrompt"]
  // Everything that can be done, and the panel it is in.
  readonly property var places:({
   historyDialog:["keepEarlier","showAllEarlier","deleteEarlier","revisionSnapshot","encryptedRevision","openVersion","openAnother","compareVersion","restoreHistory","exportEncryptedHistory","verifySignedRevision","verifySignedHistory","revisionCatalogs"],
   earlierPanel:["bringBack","copyEarlier"],otherPanel:["otherCopy","otherReplace"],
   signedHistory:["addSignedRevision","removeSignedRevision","confirmSignedHistory","addMore","startOver"],
   catalogDialog:["createCatalog","openCatalog","verifyCatalog","verifyEncryptedCatalog"],catalogCreate:["chooseVersions","confirmCatalogCreate"],
   recoveryPanel:["automaticRecovery","encryptedRecovery","plainRecovery","restoreRecovery","transactionRecovery"],transactionDialog:["openNote","inspectTransaction","recoverCopy"],identityDialog:["confirmIdentity"]})
  function init(){failOnWarning(/.*/)}
  function cleanup(){if(window){window.discardApproved=true;window.close();window.destroy();window=null}wait(0);if(launcher){launcher.destroy();launcher=null}}
  function show(engine,file,properties){
   launcher=setup.launcher(true,engine);if(file)launcher.open(fixtures+file);else launcher.createNew()
   window=editorWindow.createObject(null,Object.assign({launcher:launcher},properties||{}));verify(window)
   tryVerify(()=>launcher.controller!==null&&launcher.controller.valid,10000)
   window.requestActivate();tryVerify(()=>window.active,15000);waitForRendering(window.contentItem)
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
  // Larger text: how much the bars and buttons grow in a window, and whether two pages fit beside each other then.
  function grown(row){return Math.max(1,Math.min(row.text||1,row.width/213,row.height/280))}
  function roomForTwo(row){return row.width>=720*grown(row)}
  // No text is cut off, and none is smaller than it should be.
  function whole(root,row,name){
   if(!row.text)return
   for(const label of all(root,x=>x instanceof Label&&x.text!==""&&x.width>0)){
    if(["documentName","documentState"].includes(label.objectName))continue // A long name is shortened at every size.
    verify(!label.truncated,name+": "+label.text);verify(label.contentWidth<=label.width+1,name+": "+label.text+" "+label.contentWidth+" in "+label.width);verify(label.contentHeight<=label.height+1,name+": "+label.text+" "+label.contentHeight+" high in "+label.height)
    verify(label.font.pixelSize>=Math.floor(12*grown(row)),name+": "+label.text+" "+label.font.pixelSize)
   }
   for(const b of all(root,x=>typeof x.clicked==="function"&&x.contentItem instanceof Label))verify(b.contentItem.contentHeight<=b.height+.5,name+": "+b.text)
  }
  function test_space_data(){return [
   {tag:"larger",width:1100,height:780,share:.75,text:1.25},{tag:"large",width:1100,height:780,share:.65,text:2},{tag:"large-wide",width:1500,height:900,share:.7,text:2},{tag:"large-narrow",width:390,height:860,share:.6,text:2},{tag:"large-smallest",width:320,height:420,share:.4,text:2},
   {tag:"normal",width:1100,height:780,share:.8},{tag:"small",width:760,height:520,share:.75},{tag:"narrow",width:360,height:640,share:.7},{tag:"smallest",width:320,height:420,share:.6}]}
  function test_space(row){
   show(enginePath,"good.gmd",{width:row.width,height:row.height,textSize:row.text||1})
   tryCompare(window.contentItem,"width",row.width)
   tryVerify(()=>item("writing").height>=row.height*row.share,2000,"writing "+item("writing").height+" of "+row.height)
   // Every button lies inside the window with its whole label.
   const buttons=all(window.contentItem,x=>typeof x.clicked==="function");verify(buttons.length>=4)
   for(const b of buttons){const x=b.mapToItem(window.contentItem,0,0).x;verify(x>=0&&x+b.width<=row.width+.5,b.text+" "+x+" "+b.width);verify(b.width+.5>=b.implicitWidth,b.text);verify(b.height>=40)}
   whole(window.contentItem,row,"editor");compare(item("source").font.pixelSize,Math.round(16*(row.text||1)))
   compare(item("preview").visible,roomForTwo(row));picture("editor-"+row.tag)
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
  // A sign shows its color, and nothing of it outside of a list, also without a graphics card.
  Component{id:signs;Item{width:200;height:120
   Rectangle{anchors.fill:parent;color:"white"}
   Item{x:10;y:10;width:60;height:40;clip:true;Mark{x:10;y:46;ink:"red";kind:"close"}}
   Mark{objectName:"sign";x:100;y:10;ink:"#B02818";kind:"close"}
  }}
  function test_signs(){
   const box=signs.createObject(parent);const sign=findChild(box,"sign");tryCompare(sign,"status",Image.Ready);compare(sign.width,22)
   const count=(image,x0,y0,w,h)=>{let n=0;for(let x=x0;x<x0+w;++x)for(let y=y0;y<y0+h;++y)if(image.green(x,y)<200)++n;return n}
   waitForRendering(box);wait(50);let image=grabImage(box);compare(count(image,10,51,60,60),0);const usual=count(image,100,10,60,60);verify(usual>30,usual)
   compare(image.pixel(111,21).toString(),"#b02818");sign.zoom=2;compare(sign.width,44);tryVerify(()=>sign.drawn>=44&&sign.status===Image.Ready);waitForRendering(box);wait(100);if(evidenceDirectory!=="")image.save(evidenceDirectory+"/sign.png");image=grabImage(box);verify(count(image,100,10,60,60)>usual*3);if(evidenceDirectory!=="")image.save(evidenceDirectory+"/sign-large.png")
   for(const kind of ["tick","problem","next","back","close"]){sign.kind=kind;tryCompare(sign,"status",Image.Ready);verify(sign.line.length>0)}
   box.destroy()
  }
  function test_menu_data(){return [{tag:"wide",width:1100},{tag:"narrow",width:360},{tag:"larger",width:1100,text:1.25},{tag:"large",width:1100,text:2},{tag:"large-narrow",width:360,text:2}]}
  function test_menu(row){
   row.height=780;const made=show(enginePath,"good.gmd",{width:row.width,textSize:row.text||1});const menu=item("moreMenu")
   keyClick(Qt.Key_F10);tryVerify(()=>menu.opened)
   // Every command is in the menu once, and the keyboard reaches each one that is on.
   const listed=[];for(let i=0;i<menu.count;++i){const a=menu.itemAt(i).action;if(a&&menu.itemAt(i).visible)listed.push(a.objectName)}
   compare(listed.slice().sort().join(),commands.concat(roomForTwo(row)?[]:["undo","redo"]).sort().join())
   const reached=[];for(let i=0;i<menu.count+2;++i){keyClick(Qt.Key_Down);const at=menu.itemAt(menu.currentIndex);if(at&&at.action&&!reached.includes(at.action.objectName))reached.push(at.action.objectName)}
   for(const name of listed)if(item(name).enabled)verify(reached.includes(name),name+" of "+reached)
   verify(menu.width<=row.width);if(row.text){waitForPolish(window);wait(150)}for(let i=0;i<menu.count;++i){const at=menu.itemAt(i);if(at.visible&&at.action)whole(at,row,"menu")}picture("editor-menu-"+row.tag)
   keyClick(Qt.Key_Escape);tryVerify(()=>!menu.visible)
   // A command starts from the keyboard alone.
   keyClick(Qt.Key_F10);tryVerify(()=>menu.opened)
   for(let i=0;i<menu.count&&menu.itemAt(menu.currentIndex)?.action?.objectName!=="revisionHistory";++i)keyClick(Qt.Key_Down)
   keyClick(Qt.Key_Return);tryVerify(()=>item("historyDialog").opened)
   keyClick(Qt.Key_Escape);tryVerify(()=>!item("historyDialog").opened);verify(item("source").activeFocus||!roomForTwo(row))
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
   compare(state.documentModel.blocks[0].text,"Start");compare(state.trust,"Preview, updating…")
   tryVerify(()=>made.valid,10000);compare(state.documentModel.blocks.length,3);compare(state.trust,"Preview")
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
   const p=window.palette;verify(contrast(p.buttonText,p.button)>=7);verify(contrast(p.text,p.base)>=7);verify(contrast(p.placeholderText,p.base)>=4.5)
   for(const pair of [[editor.ink,editor.plus,7],[editor.ink,editor.minus,7],[editor.good,editor.canvas,4.5],[editor.field,editor.canvas,3],[editor.edge,editor.canvas,2.5]])
    verify(contrast(pair[0],pair[1])>=pair[2],pair[0]+" on "+pair[1]+" "+contrast(pair[0],pair[1]))
   for(const name of questions){
    const ask=item(name);ask.open();tryVerify(()=>ask.opened);verify(ask.title!=="")
    waitForPolish(window);wait(100);inside(ask,window.contentItem);clearText(ask.contentItem,ask.background.color,name)
    if(["encryptedSnapshot","protectedAction","signedRevision","closePrompt"].includes(name))picture("ask-"+row.tag+"-"+name)
    keyClick(Qt.Key_Escape)
    // The question after a stopped save needs an answer.
    if(name==="unfinishedAsk"){wait(100);verify(ask.visible);ask.close()}
    tryVerify(()=>!ask.visible)
   }
  }
  // Everything around Save, with real earlier texts, and each question at the moment it comes.
  function test_saving_data(){return test_panels_data()}
  function test_saving(row){
   const size={dark:row.dark,width:row.width,height:row.height,textSize:row.text||1},wide=roomForTwo(row),place="save/"+row.tag+"/Learning%20guide.gmd"
   let editor
   function begin(engine,file){
    cleanup()
    const made=show(engine,file,size);editor=item("writing");while(editor&&editor.accent===undefined)editor=editor.parent
    if(row.spacing){for(const name in places)spread(item(name),row.spacing);spread(item("notSaved"),row.spacing)}
    return made
   }
   function look(name,picked){
    waitForRendering(window.contentItem);waitForPolish(window);wait(100);const part=item(name);if(row.spacing){spread(part.background?part.background.parent:part,row.spacing);waitForPolish(window);wait(150)}
    inside(part,window.contentItem);clearText(part.contentItem||part,part.background?part.background.color:name==="notSaved"?editor.tint:editor.canvas,name);whole(part.contentItem||part,row,name);picture("save-"+row.tag+"-"+picked)
   }
   let made=begin(enginePath,place);const text=item("source").text;verify(made.saveable);verify(!item("save").enabled)
   item("revisionHistory").trigger();tryVerify(()=>made.earlier.length===4&&!made.busy,10000);look("historyDialog","earlier")
   compare(item("earlierRows").count,3);press("showAllEarlier");compare(item("earlierRows").count,4);press("showAllEarlier")
   compare(made.earlier[0].changed,1);item("earlierRows").itemAt(0).clicked();tryVerify(()=>item("earlierPanel").opened&&!!made.earlierText.id&&!made.busy,10000);look("earlierPanel","one")
   findChild(item("earlierPanel"),"panelBack").clicked();tryVerify(()=>item("historyDialog").opened&&!made.busy);press("deleteEarlier");tryVerify(()=>item("deleteEarlierAsk").opened);look("deleteEarlierAsk","delete")
   keyClick(Qt.Key_Escape);tryVerify(()=>!item("deleteEarlierAsk").visible);editor.closePanel();compare(made.earlier.length,0)
   // Saved, with the moment of the icon.
   item("source").insert(text.length,"- [ ] Plan the next week\n");verify(item("save").enabled);picture("save-"+row.tag+"-writing");item("save").trigger()
   const mark=item("savedMark");tryVerify(()=>mark.playing||mark.still,10000);if(row.tag==="light"){mark.still=false;for(const at of [120,260,260,260]){wait(at);if(evidenceDirectory!=="")grabImage(window.contentItem).save(evidenceDirectory+"/moment-"+Math.round(100*mark.third)+"-"+Math.round(100*mark.up)+".png")}}
   tryVerify(()=>!mark.playing,3000);tryVerify(()=>!made.busy&&!made.dirty,10000);verify(item("documentState").text.startsWith("Saved at "));picture("save-"+row.tag+"-saved")
   // It stays still when less movement is asked for.
   mark.still=true;mark.play();verify(!mark.playing)
   made=begin(fullEnginePath,place);item("source").insert(text.length,"More\n");item("save").trigger();tryVerify(()=>made.saveProblem==="full"&&!made.busy,10000);look("notSaved","not-saved");verify(item("notSaved").height<row.height*.6);verify(item("writing").height>=(row.text?40:0),"writing "+item("writing").height)
   window.close();tryVerify(()=>item("closePrompt").opened);compare(item("closePrompt").title,"Save before you close?");look("closePrompt","closing");keyClick(Qt.Key_Escape);tryVerify(()=>!item("closePrompt").visible)
   made=begin(changedEnginePath,place);item("source").insert(text.length,"More\n");item("save").trigger();tryVerify(()=>item("changedAsk").opened,10000);look("changedAsk","changed")
   press("changedCompare");tryVerify(()=>item("otherPanel").opened&&!!item("otherPanel").difference.detail&&!made.busy,10000);look("otherPanel","other");verify(!item("changedAsk").visible)
   keyClick(Qt.Key_Escape);tryVerify(()=>editor.panel==="");verify(made.dirty&&made.valid)
   made=begin(enginePath,"save/Stopped.gmd");tryVerify(()=>item("unfinishedAsk").opened,5000);look("unfinishedAsk","stopped")
   item("unfinishedAsk").close();made=begin(enginePath,"save/Locked.gmd");verify(!made.saveable);compare(item("save").text,"Save a copy");picture("save-"+row.tag+"-locked")
  }
  // Every text can be read on its ground, and a command that is off looks off.
  function clearText(root,ground,name){
   for(const label of all(root,x=>x instanceof Label&&x.text!==""&&x.enabled)){
    let back=ground;for(let at=label;at&&at!==root;at=at.parent)if(at.color!==undefined&&at.radius!==undefined&&at.color.a===1){back=at.color;break}
    for(let at=label.parent;at&&at!==root;at=at.parent)if(at.background&&at.background.color!==undefined&&at.background.color.a===1){back=at.background.color;break}
    verify(contrast(label.color,back)>=4.5,name+": "+label.text+" "+label.color+" on "+back)
   }
   for(const b of all(root,x=>typeof x.clicked==="function"&&x.text!==""&&x.on===undefined))compare(b.opacity<1||(b.background?b.background.opacity<1:false),!b.enabled,name+": "+b.text)
  }
  function spread(root,spacing){if(typeof root.clicked==="function"&&root.font!==undefined)root.font.letterSpacing=spacing;for(let i=0;root.children&&i<root.children.length;++i)spread(root.children[i],spacing)}
  function test_questions_data(){return [{tag:"small",spacing:0},{tag:"wide-letters",spacing:1.6},{tag:"large",spacing:0,text:2},{tag:"larger",spacing:0,text:1.25}]}
  function test_questions(row){
   row.width=320;row.height=420;show(enginePath,"good.gmd",{width:320,height:420,textSize:row.text||1})
   for(const name of questions){
    const ask=item(name);ask.open();tryVerify(()=>ask.opened);if(row.spacing)spread(ask.background.parent,row.spacing);waitForPolish(window);wait(150)
    inside(ask,window.contentItem);verify(ask.width<=window.width&&ask.height<=window.height,name)
    for(const b of all(ask.background.parent,x=>x.objectName==="askNo"||x.objectName!==""&&x.objectName===ask.yesName)){const y=b.mapToItem(ask.background.parent,0,0).y;verify(y>=0&&y+b.height<=ask.height+.5,name+": "+b.text+" "+y)}
    whole(ask.background.parent,row,name);verify(ask.contentItem.height>=(row.text?60:0),name+" "+ask.contentItem.height)
    if(name==="closePrompt"||row.text&&name==="changedAsk")picture("ask-"+row.tag+"-"+name)
    ask.close();tryVerify(()=>!ask.visible)
   }
  }
  // Nothing a person can press lies outside the box or shows only part of its words.
  function inside(box,frame){
   const root=box.contentItem&&box.background?box.background.parent:box
   for(const b of all(root,x=>typeof x.clicked==="function")){
    const x=b.mapToItem(root,0,0).x;verify(x>=-.5&&x+b.width<=root.width+.5,(b.text||b.says)+" "+x+" "+b.width+" "+root.width);verify(b.width+.5>=Math.min(b.implicitWidth,root.width-48),b.text+" "+b.width+" "+b.implicitWidth);verify(b.height>=40||b.width<60,b.text)
   }
  }
  function test_places(){
   show(enginePath,"good.gmd")
   for(const place in places){const panel=item(place);for(const name of places[place])verify(findChild(panel,name)!==null,place+": "+name)}
  }
  function press(name){const b=item(name);verify(b.visible,name);verify(b.enabled,name);b.clicked()}
  function local(name){return fixtures+encodeURIComponent(name)}
  function idle(){tryVerify(()=>!launcher.controller.busy,10000)}
  // A new document: the signs become the page, once, and nothing waits for it.
  function test_newPage_data(){return test_panels_data()}
  function test_newPage(row){
   const made=show(enginePath,null,{dark:row.dark,width:row.width,height:row.height,textSize:row.text||1}),wide=roomForTwo(row)
   const page=item("newPage"),picture=item("newPicture"),words=item("newWords"),preview=item("preview")
   if(row.spacing)words.font.letterSpacing=row.spacing
   if(!wide){verify(!page.visible);verify(!page.playing);keyClick("3",Qt.ControlModifier);tryVerify(()=>preview.visible)}
   verify(page.visible);verify(page.played);verify(page.playing||page.still||page.moment===page.lasts)
   // It lies inside the page, under the title, and takes no clicks or focus.
   tryVerify(()=>all(preview,x=>x.objectName==="text_0").length===1);const title=all(preview,x=>x.objectName==="text_0")[0]
   const under=()=>title.mapToItem(preview,0,title.height).y,first=()=>(picture.visible?picture:words).mapToItem(preview,0,0).y,last=()=>words.mapToItem(preview,0,words.height).y
   tryVerify(()=>!words.visible&&row.tag==="large-smallest"||first()>=under()&&last()<=preview.height,5000,first()+" under "+under()+", "+last()+" in "+preview.height);verify(words.contentWidth<=preview.width)
   verify(contrast(words.color,preview.canvas)>=4.5);verify(!page.activeFocus)
   if(wide)compare(item("source").selectedText,"Untitled")
   // The same moments as in the approved drawing.
   page.end();verify(!page.playing);compare(page.moment,page.lasts)
   for(const at of [.75,1,1.2,1.4,1.65,1.85,2.1,2.3,2.5,2.8]){page.moment=at;if(evidenceDirectory!==""){waitForRendering(window.contentItem,200);grabImage(preview).save(evidenceDirectory+"/new-"+row.tag+"-"+Math.round(at*100)+".png")}}
   page.end();if(evidenceDirectory!==""){wait(100);grabImage(window.contentItem).save(evidenceDirectory+"/new-"+row.tag+".png")}
   // Once for each document: leaving the page and coming back does not play it again.
   keyClick("1",Qt.ControlModifier);tryVerify(()=>!page.visible);keyClick("3",Qt.ControlModifier);tryVerify(()=>page.visible);verify(!page.playing);compare(page.moment,page.lasts)
   // The first letter makes it go away, also while it moves. Undo brings it back at rest.
   page.still=false;page.played=false;page.begin();verify(page.playing);tryVerify(()=>page.moment>.2&&page.moment<page.lasts)
   keyClick("1",Qt.ControlModifier);item("source").forceActiveFocus();if(wide)keyClick("2",Qt.ControlModifier)
   item("source").select(item("source").text.indexOf("Untitled"),item("source").length-1);keyClick(Qt.Key_A);verify(made.dirty);verify(!page.visible);verify(!page.playing);compare(page.moment,page.lasts)
   tryVerify(()=>made.valid,10000);compare(made.documentModel.blocks[0].text,"a")
   item("source").undo();tryVerify(()=>!made.dirty);tryVerify(()=>made.valid,10000);if(wide)tryVerify(()=>page.visible);verify(!page.playing)
   // It stays still when less movement is asked for, and stops at once when that is asked while it moves.
   if(!wide){keyClick("3",Qt.ControlModifier);tryVerify(()=>page.visible)}
   page.played=false;page.begin();verify(page.playing);page.still=true;verify(!page.playing);compare(page.moment,page.lasts)
   page.played=false;page.begin();verify(!page.playing);compare(page.moment,page.lasts)
  }
  // Some desktops give back a file name exactly as it was typed.
  Component{id:saveDialog;SaveDialog{}}
  function test_fileNames_data(){return [
   {tag:"typed without an ending",suffix:"gmd",typed:"file:///a/liste",becomes:"file:///a/liste.gmd"},{tag:"complete",suffix:"gmd",typed:"file:///a/liste.gmd",becomes:"file:///a/liste.gmd"},
   {tag:"other ending",suffix:"gmd",typed:"file:///a/liste.txt",becomes:"file:///a/liste.txt.gmd"},{tag:"dot at the end",suffix:"gmd",typed:"file:///a/liste.",becomes:"file:///a/liste.gmd"},
   {tag:"spaces and signs",suffix:"gmd",typed:"file:///a/50%25%20%23%201%3F",becomes:"file:///a/50%25%20%23%201%3F.gmd"},{tag:"dots in the name",suffix:"gmd",typed:"file:///a.b/2026.12.27",becomes:"file:///a.b/2026.12.27.gmd"},
   {tag:"two endings",suffix:"gmdrev.age",typed:"file:///a/old",becomes:"file:///a/old.gmdrev.age"},{tag:"first of two",suffix:"gmdrev.age",typed:"file:///a/old.gmdrev",becomes:"file:///a/old.gmdrev.age"},
   {tag:"both of two",suffix:"gmdrev.age",typed:"file:///a/old.gmdrev.age",becomes:"file:///a/old.gmdrev.age"},{tag:"nothing chosen",suffix:"gmd",typed:"",becomes:""}]}
  function test_fileNames(row){
   const dialog=saveDialog.createObject(null,{defaultSuffix:row.suffix});verify(dialog)
   compare(dialog.withEnding(row.typed).toString(),row.becomes);dialog.destroy()
  }
  // The desktop's own answer comes before Qt's, and it is followed while the window is open.
  function test_desktop(){
   const answer=Qt.createQmlObject("import QtQuick;QtObject{property bool known:true;property bool dark:true}",window||this)
   show(enginePath,"good.gmd",{desktop:answer});verify(window.dark);verify(item("preview").dark)
   answer.dark=false;verify(!window.dark);answer.known=false;compare(window.dark,Application.styleHints.colorScheme===Qt.Dark)
   // Without an answer about the text size it is the usual one. A change is followed at once, and the text and the place in it stay.
   compare(window.textSize,1);cleanup();const sized=Qt.createQmlObject("import QtQuick;QtObject{property bool known:true;property bool dark:false;property real textSize:1}",this)
   show(enginePath,"good.gmd",{desktop:sized});const source=item("source"),name=item("documentName"),text=source.text,page=all(item("preview"),x=>x.objectName==="text_0")[0]
   source.cursorPosition=9;compare(source.font.pixelSize,16);compare(name.font.pixelSize,16);compare(page.font.pixelSize,24)
   sized.textSize=1.25;compare(source.font.pixelSize,20);compare(name.font.pixelSize,20);compare(page.font.pixelSize,28);compare(source.text,text);compare(source.cursorPosition,9);verify(!launcher.controller.dirty)
   sized.textSize=1;compare(source.font.pixelSize,16);compare(name.font.pixelSize,16);compare(page.font.pixelSize,24);sized.destroy()
  }
  function test_newPageOnly(){
   show(enginePath,"good.gmd");verify(!item("newPage").visible);verify(!item("newPage").played)
  }
  function test_panels_data(){return [
   {tag:"light",dark:false,width:1100,height:760},{tag:"dark",dark:true,width:1100,height:760},{tag:"narrow",dark:false,width:390,height:860},{tag:"narrow-dark",dark:true,width:390,height:860},{tag:"smallest",dark:false,width:320,height:420},{tag:"wide-letters",dark:false,width:320,height:420,spacing:1.6},
   {tag:"larger",dark:false,width:1100,height:760,text:1.25},{tag:"large",dark:true,width:1500,height:900,text:2},{tag:"large-narrow",dark:false,width:390,height:860,text:2},{tag:"large-smallest",dark:true,width:320,height:420,text:2}]}
  function test_panels(row){
   const made=show(enginePath,"Learning%20guide.gmd",{dark:row.dark,width:row.width,height:row.height,textSize:row.text||1});const text=item("source").text,wide=roomForTwo(row)
   if(row.spacing)for(const name in places)spread(item(name),row.spacing) // Before they open, as with a wider font.
   const view=item("writing");let editor=view;while(editor&&editor.accent===undefined)editor=editor.parent
   function look(name,picked){
    waitForRendering(window.contentItem);wait(50);const panel=item(name);if(row.spacing){spread(panel,row.spacing);waitForPolish(window);wait(150)}
    verify(panel.opened&&panel.visible,name);if(!made.busy)verify(!made.status.startsWith("Working"),name+": "+made.status)
    compare(view.visible,wide);verify(panel.width<=(wide?440*grown(row):row.width)+.5&&panel.width>=Math.min(320,row.width)-.5)
    inside(panel,window.contentItem);clearText(panel,editor.canvas,name);whole(panel,row,name);picture("panel-"+row.tag+"-"+picked)
   }
   item("revisionHistory").trigger();look("historyDialog","versions-empty");tryVerify(()=>!made.busy)
   made.inspectRevision(local("bad.gmd"));idle();verify(made.historyProblem);look("historyDialog","versions-problem")
   made.inspectRevision(local("December 20.gmdrev"));idle();compare(item("historyHeading").text,"December 20");verify(!made.historyProblem);look("historyDialog","version")
   made.compareRevision(local("December 23.gmdrev"));idle();compare(item("historyHeading").text,"December 20 and December 23");compare(item("historySentence").text,"One line is different. The rest is the same.");look("historyDialog","versions")
   verify(!item("historyDetails").visible);findChild(item("historyDialog"),"historyTechnical").checked=true;tryVerify(()=>item("historyDetails").visible);findChild(item("historyDialog"),"historyTechnical").checked=false
   press("verifySignedHistory");look("signedHistory","signed-add")
   const signed=item("signedHistory")
   for(const v of [["December 18","alex"],["December 20","alex"],["December 23","sam"]]){signed.record=local(v[0]+".gmdrev");signed.signature=local(v[0]+".gmdrev.sig");signed.key=local(v[1]+".pub");press("addSignedRevision")}
   look("signedHistory","signed-ready");press("confirmSignedHistory");idle();compare(item("signedResult").text,"All 3 versions match their signatures");look("signedHistory","signed")
   findChild(signed,"panelBack").clicked();tryVerify(()=>item("historyDialog").opened);compare(signed.items.length,0);verify(!made.signedChain.entries)
   press("revisionCatalogs");look("catalogDialog","lists-empty")
   made.inspectCatalog(local("Learning guide list.gmdcat"));idle();compare(item("catalogSentence").text,"Not checked yet.");look("catalogDialog","list")
   press("verifyCatalog");idle();verify(!made.catalogVerified);compare(item("catalogSentence").text,"One of them needs a look.")
   compare(findChild(item("catalogRows").itemAt(2),"catalogRecordState").text,"Changed after the list was made");compare(findChild(item("catalogRows").itemAt(1),"catalogRecordState").text,"Same as when the list was made");look("catalogDialog","list-changed")
   press("createCatalog");const make=item("catalogCreate");make.records=[local("December 18.gmdrev"),local("December 20.gmdrev"),local("December 23.gmdrev")];look("catalogCreate","make-list");verify(!item("confirmCatalogCreate").enabled)
   make.records=[local("December 18.gmdrev"),local("locked.gmdrev.age")];verify(make.mixed);make.destination=local("x.gmdcat");verify(!item("confirmCatalogCreate").enabled)
   make.records=[local("locked.gmdrev.age")];verify(make.sealed&&!make.mixed);compare(make.destination.toString(),"");look("catalogCreate","make-locked-list")
   findChild(make,"panelClose").clicked();tryVerify(()=>editor.panel==="");verify(!made.catalog.catalog_sha256);compare(make.records.length,0)
   // Recovery, off and then on.
   item("recovery").trigger();look("recoveryPanel","recovery-off");const recovery=item("recoveryPanel")
   verify(!item("automaticRecovery").enabled&&!item("encryptedRecovery").enabled)
   item("source").insert(text.length,"\nMore\n");tryVerify(()=>made.valid&&made.dirty,10000);verify(item("encryptedRecovery").enabled&&item("plainRecovery").enabled)
   recovery.chosen=fixtures+"folder.gmd";recovery.keys="age1";verify(item("automaticRecovery").enabled);press("automaticRecovery");verify(!made.automaticEnabled);verify(item("autoNotice").visible);look("recoveryPanel","recovery-problem")
   press("transactionRecovery");look("transactionDialog","cut-short-empty")
   made.readReceipt(local("Cut short.gmdtxn"));idle();look("transactionDialog","cut-short-note");press("inspectTransaction");idle();compare(item("transactionResult").text,"Nothing is lost");verify(item("recoverCopy").enabled);look("transactionDialog","cut-short")
   keyClick(Qt.Key_Escape);tryVerify(()=>recovery.opened);verify(!made.transactionIntent.record_sha256);keyClick(Qt.Key_Escape);tryVerify(()=>editor.panel==="")
   item("documentIdentity").trigger();verify(!item("confirmIdentity").enabled&&item("identitySaveFirst").visible);look("identityDialog","details")
   // Opening another panel closes the first one completely.
   made.saveIdentityCopy("https://example.invalid/x.gmd","assign");verify(made.identityProblem);item("revisionHistory").trigger();verify(item("historyDialog").opened);compare(made.identityNotice,"")
   if(wide){editor.view("read");compare(editor.panel,"versions");verify(item("preview").visible);editor.view("both")}else editor.view("write")
   compare(editor.panel,"");verify(item("source").visible);compare(item("preview").visible,wide)
   compare(item("source").text,text+"\nMore\n");verify(made.dirty);tryVerify(()=>made.valid)
  }
 }
}
