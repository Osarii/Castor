<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import { onDestroy, onMount, untrack } from 'svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import Pestanas from './Pestanas.svelte';
  import { internet } from '$lib/shell/estadoInternet.svelte';
  import { direccionInternet } from '$lib/shell/direccionInternet';
  import { escritorio } from '$lib/shell/escritorio.svelte';
  import { sondearVisible } from '$lib/util/sondeo.svelte';
  import { crearNavegador, type PaginaInternet } from './servicio';
  import { seguirVista, type AreaWeb } from './geometria';
  let { visible = true }: { visible?: boolean } = $props();
  const navegador = crearNavegador();
  let entrada = $state(''), error = $state(''), ocupado = $state(false);
  let editando = false, destruido = false, aplicada = 0;
  let pagina = $state<PaginaInternet>({ url: null, tabs: [] });
  let visor: HTMLDivElement;
  let area = $state<AreaWeb | null>(null);
  let ultima = '', versionVista = $state(0);
  const activa = $derived(visible && escritorio.activa === 'navegador');
  function recibir(next: PaginaInternet) {
    if (destruido) return;
    if (JSON.stringify(pagina) !== JSON.stringify(next)) pagina = next;
    if (!editando && next.url) entrada = next.url;
  }
  async function ejecutar(action: string, data: Record<string, unknown> = {}) {
    if (ocupado) return;
    ocupado = true; error = '';
    try {
      recibir(await navegador.enviar(action, data));
      if (['navigate', 'tab_new', 'tab_switch', 'tab_close'].includes(action)) versionVista++;
    }
    catch (e) { if (!destruido) error = String(e instanceof Error ? e.message : e); }
    finally { ocupado = false; }
  }
  function navegar() {
    try { void ejecutar('navigate', { url: direccionInternet(entrada) }); }
    catch (e) { error = String(e instanceof Error ? e.message : e); }
  }
  $effect(() => {
    const revision = internet.revision, consulta = internet.consulta;
    if (consulta && revision !== aplicada && !ocupado) untrack(() => { aplicada = revision; entrada = consulta; navegar(); });
  });
  $effect(() => {
    versionVista;
    const datos = activa && area ? { visible: true, ...area } : { visible: false };
    const clave = JSON.stringify(datos) + versionVista;
    if (!pagina.tabs.length || clave === ultima) return;
    ultima = clave;
    untrack(() => { void navegador.colocar(datos).catch(e => { ultima = ''; if (!destruido) error = String(e); }); });
  });
  onMount(() => {
    const detener = seguirVista(visor, siguiente => area = siguiente);
    const salir = () => { void navegador.cerrar().catch(() => {}); };
    window.addEventListener('pagehide', salir);
    return () => { detener(); window.removeEventListener('pagehide', salir); };
  });
  sondearVisible(async () => {
    if (!pagina.tabs.length || ocupado || destruido) return;
    try { recibir(await navegador.enviar('poll')); }
    catch (e) { if (!destruido) error = String(e); }
  }, 1500, () => activa, false);
  onDestroy(() => { destruido = true; void navegador.cerrar().catch(() => {}); });
</script>

<section class="internet" aria-busy={ocupado} aria-label="Navegador de Internet">
  <Pestanas tabs={pagina.tabs} {ocupado} limite={12} puedeCrear={!!pagina.url} alAbrir={id => void ejecutar('tab_switch', { id })} alCerrar={id => void ejecutar('tab_close', { id })} alCrear={() => { if (pagina.url) void ejecutar('tab_new', { url: pagina.url }); }} />
  <div class="contenido">
  <form onsubmit={(e) => { e.preventDefault(); navegar(); }}>
    <button type="button" aria-label="Volver en el navegador" disabled={!pagina.url || ocupado} onclick={() => ejecutar('history_back')}><Icono nombre="atras" /></button>
    <button type="button" aria-label="Avanzar en el navegador" disabled={!pagina.url || ocupado} onclick={() => ejecutar('history_forward')}><Icono nombre="sig" /></button>
    <button type="button" aria-label="Recargar página" disabled={!pagina.url || ocupado} onclick={() => ejecutar('reload')}><Icono nombre="girando" /></button>
    <div class="direccion"><input aria-label="Buscar en Internet o introducir dirección" placeholder="Busca en Internet o escribe una dirección…" bind:value={entrada} onfocus={() => editando = true} onblur={() => editando = false} />
    <button type="submit" disabled={ocupado || !entrada.trim()} aria-label="Buscar o navegar"><Icono nombre="buscar" /></button></div>
  </form>
  {#if error}<div transition:suave|global class="error" role="alert">{error}</div>{/if}
  <div class="pagina" bind:this={visor}>
    {#if pagina.url}
      <button class="entrar" onclick={() => ejecutar('focus')}>Enfocar la página</button>
      {#if !activa}<p>Activa esta ventana para volver a la página.</p>{/if}
    {:else}<div class="inicio"><Icono nombre="globo" /><h1>Explora Internet</h1><p>Busca información o introduce una dirección arriba.</p></div>{/if}
  </div>
  </div>
</section>

<style>
  .internet { display:flex; height:100%; min-height:0; background:var(--panel); border-radius:var(--r-panel); overflow:hidden; }
  .contenido { display:flex; flex-direction:column; flex:1; min-width:0; min-height:0; padding:6px; gap:6px; }
  button { display:flex; align-items:center; justify-content:center; min-width:36px; min-height:36px; padding:6px; border-radius:var(--r-boton); color:var(--txt2); }
  button:hover:not(:disabled) { background:var(--hover); }
  button:disabled { opacity:.45; cursor:default; }
  form { display:flex; align-items:center; gap:4px; }
  .direccion { display:flex; align-items:center; flex:1; max-width:48rem; min-width:0; margin-inline:auto; border:1px solid var(--linea2); border-radius:var(--r-boton); background:var(--campo); }
  .direccion:focus-within { outline:2px solid var(--focus-line); outline-offset:1px; }
  input { flex:1; width:100%; min-width:0; padding:9px 12px; border:0; border-radius:inherit; background:transparent; color:var(--txt); font-size:var(--f-base); }
  input:focus-visible { outline:none; }
  .error { color:var(--rojo); font-size:.75rem; overflow-wrap:anywhere; padding:8px; background:var(--rojof); border-radius:8px; }
  .entrar { margin:auto; }
  .pagina { display:flex; flex-direction:column; flex:1; min-height:0; overflow:hidden; background:var(--campo); border-radius:var(--r-panel); }
  .inicio { margin:auto; padding:32px; text-align:center; color:var(--txt2); max-width:440px; }
  .inicio :global(.ic) { width:32px; height:32px; color:var(--pri-t); }
  h1 { color:var(--txt); font-size:1.5rem; }
  p { font-size:.8125rem; line-height:1.6; }
  @container ventana (max-width:420px) { form { flex-wrap:wrap; } .direccion { flex-basis:100%; } .inicio { padding:16px; } }
  @media(pointer:coarse) { form button, .direccion input { min-height:44px; } form button { min-width:44px; } }
</style>
