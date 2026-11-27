<script lang="ts">
  import { invoke, isTauri } from '@tauri-apps/api/core';
  import { onDestroy, untrack } from 'svelte';
  import DynamicPreview from '$lib/modulos/design/DynamicPreview.svelte';
  import type { Snapshot } from '$lib/modulos/design/service';
  import Icono from '$lib/ui/Icono.svelte';
  import { internet } from './estadoInternet.svelte';
  import { direccionInternet } from './direccionInternet';
  let { visible = true }: { visible?: boolean } = $props();
  let entrada = $state(''), error = $state(''), ocupado = $state(false), listo = false, destruido = false;
  let editando = false, sondeando = false, aplicada = 0;
  let pagina = $state<Snapshot | null>(null);
  let tabs = $state<{ id:string; title:string; url:string; active:boolean }[]>([]);
  const session = crypto.randomUUID();
  let cola = Promise.resolve();
  function dispatch<T>(_project: string, action: string, data: Record<string, unknown> = {}): Promise<T> {
    const result = cola.then(() => invoke<T>('internet_browser',{action,data:{...data,session}}));
    cola = result.then(() => {},() => {}); return result;
  }
  async function ejecutar(action: string, data: Record<string,unknown> = {}) {
    if (ocupado) return;
    ocupado = true; error = '';
    try {
      if (!isTauri()) throw new Error('La navegación integrada está disponible en la aplicación de escritorio de Quimera.');
      if (!listo) { await dispatch('', 'open'); listo = true; }
      if (destruido) { void dispatch('', 'close').catch(() => {}); return; }
      const next = await dispatch<Snapshot>('',action,data);
      if (destruido) return;
      pagina = next; entrada = next.url;
      tabs = await dispatch('', 'tabs');
    } catch(e) { if (!destruido) error = String(e instanceof Error ? e.message : e); }
    finally { ocupado = false; }
  }
  function navegar() {
    try { const url = direccionInternet(entrada); void ejecutar('navigate',{url}); }
    catch(e) { error = String(e instanceof Error ? e.message : e); }
  }
  $effect(() => {
    const revision = internet.revision, consulta = internet.consulta;
    const disponible = !ocupado;
    if (consulta && revision !== aplicada && disponible) untrack(() => { aplicada = revision; entrada = consulta; navegar(); });
  });
  $effect(() => {
    if (!visible) return;
    const reloj = setInterval(() => {
      if (!listo || ocupado || sondeando || destruido || !pagina || document.hidden) return;
      sondeando = true;
      void dispatch<Snapshot | null>('', 'poll').then(p => { if (p && !destruido && visible) { pagina = p; if (!editando) entrada = p.url; } }).catch(e => { if (!destruido && visible) error = String(e); }).finally(() => sondeando = false);
    },1500);
    return () => clearInterval(reloj);
  });
  onDestroy(() => { destruido = true; void dispatch('', 'close').catch(() => {}); });
</script>

<section class="internet" aria-busy={ocupado} aria-label="Navegador de Internet">
  <nav class="tabs" aria-label="Pestañas del navegador">
    {#each tabs as tab (tab.id)}
      <div class:activa={tab.active}><button aria-label="Abrir pestaña {tab.title || tab.url}" aria-current={tab.active ? 'page' : undefined} disabled={ocupado} onclick={() => ejecutar('tab_switch',{id:tab.id})}>{tab.title || tab.url}</button>{#if tabs.length > 1}<button aria-label="Cerrar pestaña {tab.title || tab.url}" disabled={ocupado} onclick={() => ejecutar('tab_close',{id:tab.id})}>×</button>{/if}</div>
    {/each}
    <button aria-label="Duplicar pestaña actual" title="Duplicar pestaña actual" disabled={!pagina || ocupado} onclick={() => { if (pagina) void ejecutar('tab_new',{url:pagina.url}); }}><Icono nombre="mas" /></button>
  </nav>
  <form onsubmit={(e) => { e.preventDefault(); navegar(); }}>
    <button type="button" aria-label="Volver en el navegador" disabled={!pagina || ocupado} onclick={() => ejecutar('history_back')}><Icono nombre="atras" /></button>
    <button type="button" aria-label="Avanzar en el navegador" disabled={!pagina || ocupado} onclick={() => ejecutar('history_forward')}><Icono nombre="sig" /></button>
    <button type="button" aria-label="Recargar página" disabled={!pagina || ocupado} onclick={() => { if (pagina) void ejecutar('navigate',{url:pagina.url}); }}><Icono nombre="girando" /></button>
    <input aria-label="Buscar en Internet o introducir dirección" placeholder="Busca en Internet o escribe una dirección…" bind:value={entrada} onfocus={() => editando = true} onblur={() => editando = false} />
    <button type="submit" disabled={ocupado || !entrada.trim()} aria-label="Buscar o navegar"><Icono nombre="buscar" /></button>
  </form>
  {#if error}<div class="error" role="alert">{error}</div>{/if}
  {#if ocupado}<p role="status" class="estado-carga">Cargando…</p>{/if}
  {#if pagina?.screenshot}<div class="pagina"><DynamicPreview page={pagina} project="internet" enabled={false} selected={null} {dispatch} onselect={() => {}} onpage={(p) => { pagina = p; entrada = p.url; }} onerror={(e) => error = e} onactivity={(v) => ocupado = v} /></div>
  {:else}<div class="inicio"><Icono nombre="buscar" /><h1>Explora Internet</h1><p>Busca información o introduce una dirección arriba. Las páginas se abren aquí, en el navegador de Quimera.</p></div>{/if}
</section>

<style>
  .internet { display:flex; flex-direction:column; height:100%; min-height:0; gap:10px; }
  .tabs { display:flex; overflow:auto; gap:5px; min-height:32px; }
  .tabs > div { display:flex; min-width:0; max-width:200px; border:1px solid var(--linea); border-radius:7px; }
  .tabs .activa { background:var(--sel); border-color:var(--focus-line); }
  button { display:flex; align-items:center; justify-content:center; min-width:36px; min-height:36px; padding:6px; border-radius:6px; color:var(--txt2); }
  button:hover:not(:disabled) { background:var(--hover); }
  button:disabled { opacity:.45; cursor:default; }
  .tabs button { font-size:var(--f-sec); overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  form { display:flex; align-items:center; gap:4px; }
  input { flex:1; min-width:0; padding:9px; border:1px solid var(--linea2); border-radius:8px; background:var(--campo); color:var(--txt); font-size:var(--f-base); }
  .error { color:var(--rojo); font-size:.75rem; overflow-wrap:anywhere; padding:8px; background:var(--rojof); border-radius:8px; }
  .estado-carga { margin:0; color:var(--txt2); font-size:.75rem; }
  .pagina { flex:1; min-height:120px; overflow:hidden; }
  .inicio { margin:auto; padding:32px; text-align:center; color:var(--txt2); max-width:440px; }
  .inicio :global(.ic) { width:32px; height:32px; color:var(--pri-t); }
  h1 { color:var(--txt); font-size:1.5rem; }
  p { font-size:.8125rem; line-height:1.6; }
</style>
