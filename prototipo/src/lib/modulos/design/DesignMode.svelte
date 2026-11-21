<script lang="ts">
  import { proyectos } from '$lib/estado/proyectos.svelte';
  import { chats, seleccionarChatProyecto, agregarMensajeChat } from '$lib/estado/chats.svelte';
  import { abrirChat } from '$lib/estado/navegacion.svelte';
  import { servicioChatCastor } from '$lib/servicios/chatCastor';
  import { command, designContext, type Snapshot, type Element, type Annotation, type Candidate } from './service';
  import LodgePreview from './LodgePreview.svelte';
  let project=$state(''),repo=$state(''),url=$state('http://127.0.0.1:5173'),enabled=$state(false);
  let page=$state<Snapshot|null>(null),selected=$state<Element|null>(null),annotations=$state<Annotation[]>([]),candidates=$state<Candidate[]>([]);
  let comment=$state(''),error=$state(''),busy=$state(false),ready=$state(false),editing=$state<string|null>(null);
  let history=$state<string[]>([]),index=$state(-1);
  let source=$derived(proyectos.lista.find(p=>p.id===project));
  async function run(task:()=>Promise<void>) { if(busy)return;busy=true;error='';try{await task()}catch(e){error=String(e)}finally{busy=false} }
  async function open() { await command(project,'open',{repo});annotations=await command(project,'annotations');ready=true;page=null;selected=null;history=[];index=-1; }
  async function navigate(target=url,position?:number) {
    const next=await command<Snapshot>(project,'navigate',{url:target,width:1000});
    page=next;url=next.url;selected=null;candidates=[];
    if(position!==undefined)index=position;else {history=[...history.slice(0,index+1),url];index=history.length-1;}
  }
  async function save() {
    if(editing)await command(project,'update',{id:editing,comment});
    else {if(!selected||!page)return;await command(project,'annotate',{node:selected.node,session_id:page.session_id,comment});}
    annotations=await command(project,'annotations');comment='';editing=null;
  }
  async function locate() { if(selected&&page)candidates=await command(project,'locate',{node:selected.node,session_id:page.session_id}); }
  async function send() {
    const context=chats.contextos[project];
    if(!context)throw new Error('Configura el repositorio, el commit base y los archivos de código y pruebas en el chat del proyecto.');
    const data=designContext(annotations,candidates);
    const message='Implementa las siguientes instrucciones visuales en los archivos reales. Conserva la funcionalidad y verifica con las pruebas del proyecto.\n'+JSON.stringify(data,null,2);
    const response=await servicioChatCastor.enviar(message,{...context,repo,proyecto_id:source?.trabajo_id??project});
    seleccionarChatProyecto(project);
    agregarMensajeChat(project,{rol:'usuario',texto:message});
    agregarMensajeChat(project,{rol:'asistente',texto:response.respuesta,intencion:response.intencion,plan:response.plan,objetivoId:response.objetivo_id});
    abrirChat();
  }
  function exportSnapshot() {
    const svg=document.querySelector('.design-workspace .preview svg');if(!svg)return;
    const copy=svg.cloneNode(true) as SVGElement;copy.querySelectorAll('.selection,title').forEach(e=>e.remove());
    const href=URL.createObjectURL(new Blob([new XMLSerializer().serializeToString(copy)],{type:'image/svg+xml'}));
    const link=document.createElement('a');link.href=href;link.download='lodge-capture.svg';link.click();setTimeout(()=>URL.revokeObjectURL(href),1000);
  }
</script>
<svelte:window onkeydowncapture={e=>{if(e.key==='Escape'&&(enabled||selected||editing)){e.preventDefault();selected=null;enabled=false;editing=null;}}}/>
<section class="design-workspace">
  <header><div><span class="mono">CASTOR / LODGE</span><h1>Design Mode</h1></div><span class="engine">Motor Rust · vista estática</span></header>
  <div class="project-bar">
    <label>Proyecto<select disabled={busy} bind:value={project} onchange={()=>{ready=false;page=null;annotations=[];repo=source?.repo??chats.contextos[project]?.repo??'';}}><option value="">Seleccionar proyecto</option>{#each proyectos.lista as p}<option value={p.id}>{p.nombre}</option>{/each}</select></label>
    <label class="grow">Repositorio local<input disabled={busy} bind:value={repo} placeholder="Ruta del repositorio Git" oninput={()=>ready=false}/></label>
    <button disabled={!project||!repo||busy} onclick={()=>run(open)}>Abrir proyecto</button>
  </div>
  <div class="toolbar">
    <button aria-label="Atrás" disabled={busy||index<=0} onclick={()=>run(()=>navigate(history[index-1],index-1))}>←</button>
    <button aria-label="Adelante" disabled={busy||index>=history.length-1} onclick={()=>run(()=>navigate(history[index+1],index+1))}>→</button>
    <button aria-label="Recargar" disabled={busy||!page} onclick={()=>run(()=>navigate(url,index))}>↻</button>
    <form onsubmit={e=>{e.preventDefault();void run(()=>navigate());}}><input aria-label="Dirección del servidor local" bind:value={url}/><button disabled={!ready||busy}>Ir</button></form>
    <button disabled={!page} aria-pressed={enabled} onclick={()=>{enabled=!enabled;if(!enabled)selected=null}}>Design Mode</button>
    <button disabled={!page||busy} onclick={exportSnapshot}>Captura SVG</button>
    {#if busy}<button onclick={()=>command(project,'cancel').catch(e=>error=String(e))}>Cancelar</button>{/if}
  </div>
  <p class="notice">Lodge interpreta HTML estático y un subconjunto de CSS. Las aplicaciones que necesitan JavaScript y la inspección de Servo aún requieren el adaptador del motor completo.</p>
  {#if error}<p role="alert" class="error">{error}</p>{/if}
  <div class="panels">
    <aside class="explorer"><h2>Elementos</h2>{#if page}{#each page.elements as element}<button class:active={selected?.node===element.node} onclick={()=>{selected=element;enabled=true;}}><code>{element.selector}</code></button>{/each}{:else}<p>Abre un proyecto y carga su servidor local.</p>{/if}</aside>
    <main>{#if page}<LodgePreview {page} {enabled} {selected} onselect={e=>selected=e}/>{:else}<div class="empty"><h2>Diseña sobre tu proyecto</h2><p>El DOM y la vista previa se obtienen del motor Rust de Lodge.</p></div>{/if}</main>
    <aside class="inspector"><h2>Inspector</h2>
      {#if selected}<strong>{selected.selector}</strong><p>{Math.round(selected.rect.width)} × {Math.round(selected.rect.height)} px</p>
        <button onclick={()=>selected=page?.elements.find(e=>e.node===selected?.parent)??null}>Seleccionar padre</button>
        <details><summary>HTML acotado y saneado</summary><pre>{selected.html}</pre></details>
        <details open><summary>Estilos computados por Lodge</summary><dl>{#each Object.entries(selected.computed) as [key,value]}<dt>{key}</dt><dd>{value}</dd>{/each}</dl></details>
        <button onclick={()=>run(locate)} disabled={busy}>Localizar código</button>
        {#each candidates as c}<p><code>{c.file}:{c.line}</code><small>Coincidencia candidata; revisar antes de editar.</small></p>{/each}
      {:else}<p>Activa Design Mode y selecciona un elemento.</p>{/if}
      <label>Instrucción<textarea bind:value={comment} rows="4" placeholder="Describe el cambio que necesitas" maxlength="8000"></textarea></label>
      <button disabled={busy||!comment.trim()||(!selected&&!editing)} onclick={()=>run(save)}>{editing?'Guardar comentario':'Crear anotación'}</button>
      <h2>Anotaciones · {annotations.length}</h2>
      {#each annotations as a}<article><strong>{a.element.selector}</strong><p>{a.comment}</p><small>{a.status} · {a.page_url}</small><div><button onclick={()=>{editing=a.id;comment=a.comment;}}>Editar</button><button onclick={()=>run(async()=>{await command(project,'delete',{id:a.id});annotations=await command(project,'annotations');})}>Eliminar</button><button onclick={()=>run(async()=>{await navigate(a.page_url);selected=page?.elements.find(e=>e.selector===a.element.selector)??null;if(!selected)throw new Error('El elemento ya no coincide con la página.');enabled=true;})}>Volver</button></div></article>{/each}
      <button class="primary" disabled={busy||annotations.length===0} onclick={()=>run(send)}>Enviar al agente</button>
      <small>Se prepara el plan en el chat existente. Las anotaciones se conservan; la ejecución se inicia desde Fiber.</small>
    </aside>
  </div>
</section>
<style>
  .design-workspace{height:100%;display:flex;flex-direction:column;padding:24px;gap:12px;color:var(--tx);background:var(--bg)}header,.project-bar,.toolbar{display:flex;align-items:center;gap:10px}header{justify-content:space-between}h1{font-size:26px;margin:4px 0}h2{font-size:14px;margin:12px 0}.mono,.engine,small{font-size:11px;color:var(--tx-2)}label{display:flex;flex-direction:column;gap:5px;font-size:12px}input,select,textarea,button{font:inherit;color:inherit;background:var(--bloque);border:1px solid var(--line);border-radius:8px;padding:9px}button{cursor:pointer}button:disabled{opacity:.45;cursor:default}button[aria-pressed=true],.active{outline:2px solid #4387e9}.grow,.toolbar form{flex:1}.toolbar form{display:flex;gap:6px}.toolbar input{width:100%}.notice{margin:0;font-size:12px;color:var(--tx-2)}.error{padding:12px;background:#b2222222;border:1px solid #b22222}.panels{display:flex;flex:1;min-height:300px;overflow:hidden;border:1px solid var(--line);border-radius:12px}aside{padding:14px;overflow:auto;resize:horizontal;min-width:180px;background:var(--bloque)}.explorer{width:200px}.explorer button{display:block;width:100%;text-align:left;margin-bottom:6px;overflow-wrap:anywhere}.inspector{width:310px;min-width:260px;border-left:1px solid var(--line)}main{flex:1;min-width:200px;overflow:hidden}.empty{padding:40px;text-align:center}pre{white-space:pre-wrap;overflow-wrap:anywhere;font-size:11px}dl{display:grid;grid-template-columns:1fr 1fr;font-size:12px;gap:6px}dd{margin:0}article{border:1px solid var(--line);border-radius:8px;padding:10px;margin:10px 0}article p{white-space:pre-wrap}article div{display:flex;flex-wrap:wrap;gap:4px;margin-top:8px}small{display:block;overflow-wrap:anywhere;margin-top:8px}.primary{width:100%;margin-top:12px}code{font-size:11px}textarea{width:100%;box-sizing:border-box}@media(max-width:1000px){.explorer{display:none}.project-bar{flex-wrap:wrap}.toolbar{flex-wrap:wrap}.design-workspace{padding:12px}}
</style>
