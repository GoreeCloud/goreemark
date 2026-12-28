// Checks the built module as a web app would use it. Usage: node web/check.mjs FILE.wasm
import {readFile} from "node:fs/promises";
import assert from "node:assert/strict";
const module=await WebAssembly.compile(await readFile(process.argv[2]));
assert.deepEqual(WebAssembly.Module.imports(module),[],"the module must not import anything");
const {memory,room,read,form,answer}=(await WebAssembly.instantiate(module,{})).exports,text=new TextDecoder(),bytes=new TextEncoder();
const put=data=>{const at=room(data.length);new Uint8Array(memory.buffer,at,data.length).set(data);},take=length=>JSON.parse(text.decode(new Uint8Array(memory.buffer,answer(),length)));
const page=(source,extended=false)=>{put(bytes.encode(source));return take(read(extended?1:0));},M="<!-- goreemark:0.1 -->\n";
const plan=page(M+"# Größe\n\n- [x] Fenster\n\n```gmd:chart bar\ntitle: Costs\nPaint | 140\n```\n");
assert.deepEqual(plan.blocks.map(b=>b.kind),["heading","list","chart"]);assert.equal(plan.blocks[0].runs[0].t,"Größe");assert.equal(plan.blocks[1].items[0].task.done,true);
assert.deepEqual(page("| A |\n|-|\n| 1 |\n",true).blocks.map(b=>b.kind),["table"]);
assert.equal(page(M+"\n```gmd:chart bar\nno\n```\n").line,3);assert.match(page("\0").error,/control/);assert.deepEqual(page("").blocks,[]);
const source=bytes.encode(M+"```gmd:form\ntitle: B\ninput integer n | N | 1 | 9 | 2\nshow n * 10\n```\n"),entries=bytes.encode('[["n","3"]]');
put(new Uint8Array([...source,...entries]));assert.equal(take(form(source.length,1)).outputs[0].value,"30");
// The longest document, many times: the memory stays bounded and answers stay right.
const long=M+"word **bold** [link](https://example.org) \n\n".repeat(5900),start=performance.now();
for(let i=0;i<20;i++)assert.equal(page(long).blocks.length,5900);
assert.ok(memory.buffer.byteLength<128*1024*1024,"memory "+memory.buffer.byteLength);
assert.match(page("x".repeat(256*1024+1)).error,/byte limit/);
// Broken input of every kind ends with an answer, not with a trap.
let seed=7;const random=n=>(seed=(seed*1103515245+12345)&0x7fffffff)%n,parts=["# ","- [ ] ","> ","```gmd:chart bar\n","```\n","| a | b |\n|-|-|\n","**","](","[x](","\n\n","  ","<!--","-->","&amp;","𝒳","1. ","title: x\n","gmd:form","\t","~~","<div>\n"];
for(let i=0;i<4000;i++){const p=page((random(2)?M:"")+Array.from({length:random(40)},()=>parts[random(parts.length)]).join(""),!!random(2));assert.ok(p.blocks||typeof p.error==="string");}
console.log("goreemark-web: no imports, pages, forms, limits and 4000 broken documents PASS ("+Math.round((performance.now()-start)/1000)+" s)");
