// Local Chromium layout smoke. Explicit browser path, private profile, pipe only.
import {spawn} from 'node:child_process';
import {mkdtemp, writeFile, rm} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join, resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import assert from 'node:assert/strict';
const [browser,html,output]=process.argv.slice(2);
if(!browser||!html||!output) throw Error('usage: node check_layout_browser.mjs CHROME HTML EVIDENCE_DIR');
const dir=await mkdtemp(join(tmpdir(),'gmd-layout-'));
const child=spawn(browser,['--headless','--disable-gpu','--disable-background-networking','--disable-component-update','--disable-sync','--no-first-run','--no-default-browser-check','--remote-debugging-pipe','--user-data-dir='+dir,'about:blank'],{stdio:['ignore','ignore','ignore','pipe','pipe']});
let seq=0,buffer='',pending=new Map();
child.stdio[4].setEncoding('utf8');
child.stdio[4].on('data',chunk=>{
 buffer+=chunk;
 for(let end;(end=buffer.indexOf('\0'))>=0;){
  const packet=buffer.slice(0,end);buffer=buffer.slice(end+1);
  const msg=JSON.parse(packet);const p=pending.get(msg.id);
  if(p){pending.delete(msg.id);clearTimeout(p.timer);msg.error?p.reject(Error(msg.error.message)):p.resolve(msg.result);}
 }
});
function send(method,params={},sessionId){
 const id=++seq;
 return new Promise((resolve,reject)=>{
  const timer=setTimeout(()=>{pending.delete(id);reject(Error('CDP timeout: '+method));},8000);
  pending.set(id,{resolve,reject,timer});
  child.stdio[3].write(JSON.stringify({id,method,params,...(sessionId?{sessionId}:{})})+'\0');
 });
}
let session;
const call=(method,params={})=>send(method,params,session);
async function evaluate(expression){
 const r=await call('Runtime.evaluate',{expression,returnByValue:true,awaitPromise:true});
 if(r.exceptionDetails)throw Error('browser evaluation failed');
 return r.result.value;
}
const state=()=>evaluate(`(()=>{const c=document.querySelector('.gmd-columns'),g=document.querySelector('.gmd-grid');
 const rects=e=>[...e.children].map(x=>{const r=x.getBoundingClientRect();return [r.x,r.y,r.width]});
 return {cols:getComputedStyle(c).gridTemplateColumns,grid:getComputedStyle(g).gridTemplateColumns,
 display:getComputedStyle(g).display,cardBorder:getComputedStyle(g.children[0]).borderTopWidth,
 breakInside:getComputedStyle(g.children[0]).breakInside,cr:rects(c),gr:rects(g),width:innerWidth,scroll:document.documentElement.scrollWidth,
 headings:[...document.querySelectorAll('.gmd-panel h3')].map(x=>x.textContent)};})()`);
try {
 const {targetId}=await send('Target.createTarget',{url:'about:blank'});
 ({sessionId:session}=await send('Target.attachToTarget',{targetId,flatten:true}));
 await call('Page.enable');
 const url=pathToFileURL(resolve(html)).href;
 await call('Page.navigate',{url});
 for(let i=0;i<40;i++){
   if(await evaluate('document.readyState==="complete" && location.href==='+JSON.stringify(url)))break;
   await new Promise(r=>setTimeout(r,100));
 }
 const records=[];
 for(const [width,cols,tracks] of [[1280,2,3],[800,2,2],[320,1,1]]){
   await call('Emulation.setDeviceMetricsOverride',{width,height:1000,deviceScaleFactor:1,mobile:false});
   const r=await state();
   assert.equal(r.width,width);assert.equal(r.cols.split(' ').length,cols);
   assert.equal(r.grid.split(' ').length,tracks);assert.equal(r.display,'grid');assert.equal(r.cardBorder,'1px');assert.ok(r.scroll<=width);
   assert.deepEqual(r.headings,['Reading','Practice','Science','History','Mathematics','Language']);
   if(width===320){assert.equal(r.cr[0][0],r.cr[1][0]);assert.ok(r.cr[1][1]>r.cr[0][1]);}
   else {assert.equal(r.cr[0][1],r.cr[1][1]);assert.ok(r.cr[1][0]>r.cr[0][0]);}
   records.push({width,...r});
   const shot=await call('Page.captureScreenshot',{format:'png',captureBeyondViewport:false});
   await writeFile(join(output,'layout-'+width+'.png'),Buffer.from(shot.data,'base64'));
 }
 await call('Emulation.setEmulatedMedia',{media:'print'});
 const printed=await state();assert.equal(printed.display,'block');assert.equal(printed.breakInside,'avoid');
 assert.equal(printed.gr[0][0],printed.gr[1][0]);assert.ok(printed.gr[1][1]>printed.gr[0][1]);
 await call('Emulation.setEmulatedMedia',{media:'screen'});
 const blocked=await evaluate(`(()=>{const s=document.createElement('style');s.textContent='.gmd-grid{display:none!important}';document.head.append(s);return getComputedStyle(document.querySelector('.gmd-grid')).display;})()`);
 assert.equal(blocked,'grid');
 await writeFile(join(output,'layout-browser.json'),JSON.stringify({records,printed,unauthorizedStyleBlocked:true},null,2));
 console.log('Chromium computed layout checks passed: 1280/800/320px, print stacking, unauthorized CSS blocked');
} finally {
 try {await send('Browser.close');}catch{}
 if(child.exitCode===null)child.kill();
 await new Promise(r=>setTimeout(r,500));
 await rm(dir,{recursive:true,force:true});
}
