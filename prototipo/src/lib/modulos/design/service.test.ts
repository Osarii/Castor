import { test, expect } from 'bun:test';
import { hitTest, designContext, type Snapshot, type Element, type Annotation } from './service';
const parent={node:1,tag:'div',rect:{x:0,y:0,width:500,height:200}} as Element;
const child={node:2,parent:1,tag:'button',selector:'#save',rect:{x:20,y:30,width:100,height:40}} as Element;
const page={elements:[parent,child]} as Snapshot;
test('selects smallest matching Lodge element in document coordinates',()=>{expect(hitTest(page,30,40)?.node).toBe(2);expect(hitTest(page,300,100)?.node).toBe(1);expect(hitTest(page,900,900)).toBeNull();});
test('agent context preserves each instruction and source uncertainty',()=>{
 const a={id:'a',project_id:'p',session_id:'s',page_url:'http://localhost/',element:child,comment:'Make larger'} as Annotation;
 const ctx=designContext([a],[]);expect(ctx.annotations[0].user_instruction).toBe('Make larger');expect(ctx.annotations[0].element.node).toBe(2);expect(ctx.source.confidence).toBe('requires-review');
 expect(()=>designContext([],[])).toThrow();expect(()=>designContext([a,{...a,project_id:'other'}],[])).toThrow();
});

test('equal bounds prefer deepest element rather than its container',()=>{const nested={...child,rect:parent.rect};expect(hitTest({elements:[parent,nested]} as Snapshot,10,10)?.node).toBe(2);});
