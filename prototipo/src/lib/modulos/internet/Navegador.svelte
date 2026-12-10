<script lang="ts">
  import { escalonarTarjetas } from '$lib/ui/movimiento/vista.svelte';
  import { relleno } from '$lib/ui/movimiento';
  import { onDestroy, onMount, untrack } from 'svelte';
  import PaginaHerramienta from '$lib/ui/pagina/PaginaHerramienta.svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { proyectos, cargarProyectos, chats } from '$lib/estado';
  import { apps } from '$lib/servicios/apps';
  import { previewApp } from '$lib/modulos/apps/preview.svelte';
  import EtiquetaRodante from '$lib/ui/botones/EtiquetaRodante.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import ProyectoNavegador from './ProyectoNavegador.svelte';
  import { tareasVisibles } from '$lib/estado/tareas.svelte';
  import { agruparTareas } from '../hoy/hoyModelo';
  import { ultimoIntegrado } from '../proyecto/cierre/recorridoModelo';
  import { enEscritorio } from '$lib/shell/escritorio.svelte';
  import Pestanas from './Pestanas.svelte';
  import { internet } from '$lib/shell/estadoInternet.svelte';
  import { direccionInternet } from '$lib/shell/direccionInternet';
  import { usarNavegacion } from '$lib/estado/navegacion.svelte';
  import { sondearVisible } from '$lib/util/sondeo.svelte';
  import { crearNavegador, type PaginaInternet } from './servicio';
  import { seguirVista, type AreaWeb } from './geometria';
  let { visible = true }: { visible?: boolean } = $props();
  const navegador = crearNavegador();
  const { irDiseno, irProyecto } = usarNavegacion();
  let entrada = $state(''), error = $state(''), ocupado = $state(false);
  let reintentar = $state<() => void>();
  let direccion = $state<HTMLInputElement>();
  const grupos = $derived(agruparTareas(tareasVisibles()));
  const locales = $derived(proyectos.lista.flatMap(proyecto => {
    const carpeta = chats.contextos[proyecto.id]?.importacion?.repo || proyecto.repo || chats.contextos[proyecto.id]?.repo;
    const tareas = grupos.get(proyecto.id) ?? [];
    const cierre = ultimoIntegrado(tareas);
    const mision = [...(cierre?.objetivo.tareas ?? tareas.flatMap(t => t.objetivo.tareas))]
      .reverse().find(f => f.mision)?.mision ?? undefined;
    return carpeta || cierre ? [{ proyecto, carpeta, objetivo: cierre?.id, mision }] : [];
  }));
  const pruebaSinProyecto = $derived(previewApp.activa && !locales.some(item => item.carpeta === previewApp.activa?.repo)
    ? previewApp.activa : null);
  let editando = false, destruido = false, aplicada = 0;
  let pagina = $state<PaginaInternet>({ url: null, tabs: [] });
  let visor: HTMLDivElement;
  let area = $state<AreaWeb | null>(null);
  let ultima = '', versionVista = $state(0);
  function recibir(next: PaginaInternet) {
    if (destruido) return;
    if (JSON.stringify(pagina) !== JSON.stringify(next)) pagina = next;
    if (!editando) entrada = next.url ?? '';
  }
  async function ejecutar(action: string, data: Record<string, unknown> = {}) {
    if (ocupado) return;
    ocupado = true; error = '';
    reintentar = () => void ejecutar(action, data);
    try {
      recibir(await navegador.enviar(action, data));
      if (['navigate', 'tab_new', 'tab_switch', 'tab_close'].includes(action)) versionVista++;
    }
    catch (e) { if (!destruido) error = String(e instanceof Error ? e.message : e); }
    finally { ocupado = false; }
  }
  function navegar() {
    try {
      const url = direccionInternet(entrada);
        direccion?.blur();
      void ejecutar('navigate', { url });
    } catch (e) {
      error = String(e instanceof Error ? e.message : e);
      reintentar = undefined;
      direccion?.focus();
    }
  }
  $effect(() => {
    const revision = internet.revision, consulta = internet.consulta;
    if (consulta && revision !== aplicada && !ocupado) untrack(() => { aplicada = revision; entrada = consulta; navegar(); });
  });
  $effect(() => {
    versionVista;
    const datos = visible && area ? { visible: true, ...area } : { visible: false };
    const clave = JSON.stringify(datos) + versionVista;
    if (!pagina.tabs.length || clave === ultima) return;
    ultima = clave;
    untrack(() => { void navegador.colocar(datos).catch(e => {
      if (destruido || clave !== ultima) return;
      ultima = '';
      error = String(e);
      reintentar = () => { error = ''; versionVista++; };
    }); });
  });
  onMount(() => {
    if (!proyectos.cargado && !proyectos.cargando) void cargarProyectos();
    const detener = seguirVista(visor, siguiente => area = siguiente);
    const salir = () => { void navegador.cerrar().catch(() => {}); };
    window.addEventListener('pagehide', salir);
    return () => { detener(); window.removeEventListener('pagehide', salir); };
  });
  sondearVisible(async () => {
    if (!pagina.tabs.length || ocupado || destruido) return;
    try { recibir(await navegador.enviar('poll')); }
    catch (e) {
      if (destruido || ocupado || error) return;
      error = String(e);
      reintentar = () => void ejecutar('poll');
    }
  }, 1500, () => visible, false);
  onDestroy(() => { destruido = true; void navegador.cerrar().catch(() => {}); });
  async function abrirPreview(url: string) {
    if (ocupado || previewApp.activa?.url !== url) return;
    error = '';
    reintentar = () => {
      if (previewApp.activa?.url === url) void abrirPreview(url);
      else error = 'La prueba local ya no está activa.';
    };
    try { await apps('abrir_preview', { url }); }
    catch (e) { if (!destruido) error = String(e instanceof Error ? e.message : e); }
  }
  async function abrirEnSistema(url: string) {
    if (previewApp.activa?.url === url) await apps('abrir_preview', { url });
    else await (await import('@tauri-apps/plugin-opener')).openUrl(url);
  }

  function atajoDireccion(e: KeyboardEvent) {
    if (!visible || e.defaultPrevented || !(e.metaKey || e.ctrlKey) || e.altKey || e.shiftKey || e.key.toLowerCase() !== 'l') return;
    e.preventDefault();
    direccion?.focus();
    direccion?.select();
  }
</script>

<svelte:window onkeydown={atajoDireccion} />

<section class="panel-aplicacion vista-escritorio" aria-busy={ocupado} aria-label="Navegador de Internet">
  <PaginaHerramienta titulo="Navegador" soloBarra>
    {#snippet controles()}
      <form class="navegacion" id="navegacion-internet" onsubmit={e => { e.preventDefault(); navegar(); }}>
        {#if pagina.url}
          <div class="historial">
            <button class="control-vista icono-vista" type="button" aria-label="Atrás" title="Atrás" disabled={ocupado} onclick={() => ejecutar('history_back')}><Icono nombre="atras" /></button>
            <button class="control-vista icono-vista" type="button" aria-label="Adelante" title="Adelante" disabled={ocupado} onclick={() => ejecutar('history_forward')}><Icono nombre="sig" /></button>
            <button class="control-vista icono-vista" type="button" aria-label="Recargar página" title="Recargar" disabled={ocupado} onclick={() => ejecutar('reload')}><Icono nombre="girando" /></button>
          </div>
        {/if}
        <div class="direccion">
          <input aria-label="Dirección o búsqueda" aria-keyshortcuts="Meta+L Control+L" title="Enfocar dirección (⌘L)" placeholder="Dirección o búsqueda" bind:this={direccion} bind:value={entrada}
            onfocus={() => editando = true} onblur={() => editando = false} />
        </div>
      </form>
    {/snippet}
    {#snippet principal()}
      <button class="control-vista primaria-vista" use:relleno form="navegacion-internet" type="submit" disabled={ocupado || !entrada.trim()}>
        <Icono nombre="buscar" /><EtiquetaRodante>Ir</EtiquetaRodante>
      </button>
    {/snippet}
  </PaginaHerramienta>

  {#if error}
    <div class="aviso">
      <span role="alert">{error}</span>
      {#if reintentar}<button class="control-vista" onclick={() => reintentar?.()}>Reintentar</button>{/if}
    </div>
  {/if}
  {#if ocupado && pagina.url}<p class="estado-escritorio" role="status">Abriendo página…</p>{/if}
    {#if pagina.tabs.length}
      <Pestanas tabs={pagina.tabs} {ocupado} limite={12} puedeCrear={!!pagina.url}
        alAbrir={id => void ejecutar('tab_switch', { id })} alCerrar={id => void ejecutar('tab_close', { id })}
        alCrear={() => { if (pagina.url) void ejecutar('tab_new', { url: pagina.url }); }} />
    {/if}
  <div class="cuerpo" data-momento-contenido>
    <div class="pagina" bind:this={visor}
      use:escalonarTarjetas={{ pantalla: 'navegador', lista: !!pagina.url || proyectos.cargado, visible }}>
      {#if pagina.url}
        <div class="inicio">
          <button class="control-vista" disabled={!visible} onclick={() => ejecutar('focus')}>Enfocar página</button>
        </div>
      {:else if ocupado}
        <div class="inicio"><CargaEscritorio mensaje="Abriendo página…" /></div>
      {:else}
        <PaginaHerramienta sinEntrada expandir>
          {#if pruebaSinProyecto}
            <Tarjeta titulo="Prueba local activa">
              <div class="prueba">
                <span class="seleccionable">{pruebaSinProyecto.url}</span>
                <button class="control-vista" onclick={() => pruebaSinProyecto && void abrirPreview(pruebaSinProyecto.url)}>Abrir en el navegador</button>
              </div>
            </Tarjeta>
          {/if}
          {#if proyectos.cargando && !locales.length}<CargaEscritorio mensaje="Buscando proyectos locales…" />{/if}
          {#if proyectos.error}
            <EstadoVacio tipo="error" titulo={locales.length ? 'Proyectos sin actualizar' : 'No se pudieron cargar los proyectos'} detalle={proyectos.error.mensaje}>
              <button class="control-vista" onclick={cargarProyectos}>Reintentar</button>
            </EstadoVacio>
          {/if}
          {#if locales.length}
            <h2>Vistas previas de proyectos</h2>
            <div class="proyectos" use:navegarFilas>
              {#each locales as { proyecto, carpeta, objetivo, mision } (proyecto.id)}
                <ProyectoNavegador id={proyecto.id} nombre={proyecto.nombre} {carpeta} {objetivo} {mision} {visible}
                  prueba={carpeta && previewApp.activa?.repo === carpeta ? previewApp.activa?.url : undefined}
                  abrirDiseno={() => irProyecto(proyecto.id, 'diseno')} abrirNavegador={abrirEnSistema}
                  abrirWeb={url => irDiseno(proyecto.id, url)} />
              {/each}
            </div>
          {:else if !pruebaSinProyecto && !proyectos.cargando && !proyectos.error}
            <EstadoVacio icono="globo" titulo="Abre una página" detalle={enEscritorio ? 'Escribe una dirección o búsqueda.' : 'El navegador integrado está disponible en la aplicación de escritorio.'}>
              {#if enEscritorio}<button class="control-vista" onclick={() => direccion?.focus()}>Escribir dirección</button>{/if}
            </EstadoVacio>
          {/if}
        </PaginaHerramienta>
      {/if}
    </div>
  </div>
</section>

<style>
  .navegacion { display:flex; align-items:center; flex-wrap:wrap; flex:none; gap:6px; max-width:100%; }
  .historial { display:flex; gap:2px; }
  .direccion { display:flex; align-items:center; flex:1 1 180px; min-width:0; border:1px solid var(--linea2); border-radius:var(--r-control); background:var(--campo); }
  .direccion:has(input:focus-visible) { outline:2px solid var(--focus-line); outline-offset:1px; }
  .direccion input { flex:1; min-width:0; min-height:32px; padding:0 8px; border:0; background:transparent; color:var(--txt); font:inherit; }
  .direccion input:focus-visible { outline:none; }
  .aviso { display:flex; align-items:center; gap:8px; padding:6px 12px; color:var(--rojo); font-size:var(--f-sec); overflow-wrap:anywhere; }
  .cuerpo,.pagina { display:flex; min-width:0; min-height:0; flex:1; }
  .cuerpo { overflow:hidden; }
  .pagina { flex-direction:column; overflow:auto; background:var(--centro); }
  h2 { margin:0; color:var(--txt2); font-size:var(--f-vista); }
  .proyectos { display:grid; gap:8px; grid-template-columns:repeat(auto-fit,minmax(min(100%,320px),1fr)); }
  .prueba { display:flex; gap:8px; align-items:center; flex-wrap:wrap; overflow-wrap:anywhere; }
  .inicio { display:grid; gap:12px; align-content:start; padding:12px; }
</style>
