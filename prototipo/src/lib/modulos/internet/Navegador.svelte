<script lang="ts">
  import { onDestroy, onMount, untrack } from 'svelte';
  import PaginaQuimera from '$lib/ui/pagina/PaginaQuimera.svelte';
  import SeccionPagina from '$lib/ui/pagina/SeccionPagina.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import VacioPagina from '$lib/ui/pagina/VacioPagina.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { proyectos, cargarProyectos, chats } from '$lib/estado';
  import { apps } from '$lib/servicios/apps';
  import { previewApp } from '$lib/modulos/apps/preview.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import ProyectoNavegador from './ProyectoNavegador.svelte';
  import { tareasVisibles } from '$lib/estado/tareas.svelte';
  import { ladosDeTareas } from '../hoy/portadaHoyModelo';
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

  async function abrirAfuera(url: string) {
    error = '';
    reintentar = () => void abrirAfuera(url);
    try { await abrirEnSistema(url); }
    catch (e) { if (!destruido) error = String(e); }
  }

  function atajoDireccion(e: KeyboardEvent) {
    if (!visible || e.defaultPrevented || !(e.metaKey || e.ctrlKey) || e.altKey || e.shiftKey || e.key.toLowerCase() !== 'l') return;
    e.preventDefault();
    direccion?.focus();
    direccion?.select();
  }
</script>

<svelte:window onkeydown={atajoDireccion} />

<section class="navegador" class:abierta={!!pagina.url} aria-busy={ocupado} aria-label="Navegador de Internet">
  <div class="cabecera">
    {#if !pagina.url}<h1>¿Adónde querés ir?</h1>{/if}
    <div class="herramientas">
    {#if pagina.tabs.length}
      <Pestanas discreta tabs={pagina.tabs} {ocupado} limite={12} puedeCrear={!!pagina.url}
        alAbrir={id => void ejecutar('tab_switch', { id })} alCerrar={id => void ejecutar('tab_close', { id })}
        alCrear={() => { if (pagina.url) void ejecutar('tab_new', { url: pagina.url }); }} />
    {/if}
      <form class="navegacion" id="navegacion-internet" onsubmit={e => { e.preventDefault(); navegar(); }}>
        {#if pagina.url}
          <div class="historial">
            <button class="control-vista icono-vista" type="button" aria-label="Atrás" title="Atrás" disabled={ocupado} onclick={() => ejecutar('history_back')}><Icono nombre="atras" /></button>
            <button class="control-vista icono-vista" type="button" aria-label="Adelante" title="Adelante" disabled={ocupado} onclick={() => ejecutar('history_forward')}><Icono nombre="sig" /></button>
            <button class="control-vista icono-vista" type="button" aria-label="Recargar página" title="Recargar" disabled={ocupado} onclick={() => ejecutar('reload')}><Icono nombre="girando" /></button>
          </div>
        {/if}
        <div class="direccion">
          <input aria-label="Dirección o búsqueda" aria-keyshortcuts="Meta+L Control+L" title={pagina.url ? entrada : "Enfocar dirección (⌘L)"} placeholder="Dirección o búsqueda" bind:this={direccion} bind:value={entrada}
            onfocus={() => editando = true} onblur={() => editando = false} />
        </div>
        <BotonPagina tamano={pagina.url ? 'fila' : 'portada'} variante={pagina.url ? 'discreto' : 'lleno'} type="submit" aria-label="Ir a la dirección o buscar" disabled={ocupado || !entrada.trim()}><Icono nombre="buscar" />{#if !pagina.url}Ir{/if}</BotonPagina>
      </form>
      {#if pagina.url}
        <BotonPagina tamano="fila" variante="discreto" disabled={!visible} aria-label="Enfocar página" title="Enfocar página" onclick={() => ejecutar('focus')}><Icono nombre="cursor" /></BotonPagina>
        <BotonPagina tamano="fila" variante="discreto" onclick={() => pagina.url && void abrirAfuera(pagina.url)} title="Abrir afuera" aria-label="Abrir afuera"><Icono nombre="globo" /></BotonPagina>
      {/if}
    </div>
  </div>
  {#if error}
    <div class="aviso">
      <span role="alert">{error}</span>
      {#if reintentar}<BotonPagina tamano="fila" variante="suave" onclick={() => reintentar?.()}>Reintentar</BotonPagina>{/if}
    </div>
  {/if}
  {#if ocupado && pagina.url}<p class="estado-escritorio" role="status">Abriendo página…</p>{/if}
  <div class="cuerpo" data-momento-contenido>
    <div class="pagina" bind:this={visor}>
      {#if !pagina.url && ocupado}
        <div class="inicio"><CargaEscritorio mensaje="Abriendo página…" /></div>
      {:else if !pagina.url}
        <PaginaQuimera etiqueta="Vistas locales">
          {#if pruebaSinProyecto}
            <SeccionPagina titulo="Prueba local activa">
              <div class="prueba">
                <span class="seleccionable">{pruebaSinProyecto.url}</span>
                <BotonPagina tamano="fila" variante="suave" onclick={() => pruebaSinProyecto && void abrirPreview(pruebaSinProyecto.url)}>Abrir en el navegador</BotonPagina>
              </div>
            </SeccionPagina>
          {/if}
          {#if proyectos.cargando && !locales.length}<CargaEscritorio mensaje="Buscando proyectos locales…" />{/if}
          {#if proyectos.error}
            <div role="alert"><VacioPagina frase={locales.length ? 'Proyectos sin actualizar' : 'No se pudieron cargar los proyectos'}>{#snippet accion()}
              <BotonPagina tamano="fila" variante="suave" onclick={cargarProyectos}>Reintentar</BotonPagina>
            {/snippet}</VacioPagina><p>{proyectos.error.mensaje}</p></div>
          {/if}
          {#if locales.length}
            <SeccionPagina titulo="Vistas locales de proyectos">
            <div class="proyectos" use:navegarFilas>
              {#each locales as { proyecto, carpeta, objetivo, mision } (proyecto.id)}
                <ProyectoNavegador id={proyecto.id} nombre={proyecto.nombre} {carpeta} {objetivo} {mision} {visible} lados={ladosDeTareas(grupos.get(proyecto.id) ?? [])}
                  prueba={carpeta && previewApp.activa?.repo === carpeta ? previewApp.activa?.url : undefined}
                  abrirDiseno={() => irProyecto(proyecto.id, 'diseno')} abrirNavegador={abrirEnSistema}
                  abrirWeb={url => irDiseno(proyecto.id, url)} />
              {/each}
            </div></SeccionPagina>
          {:else if !pruebaSinProyecto && !proyectos.cargando && !proyectos.error}
            <VacioPagina frase={enEscritorio ? 'No hay proyectos con vista local.' : 'El navegador integrado está disponible en la aplicación de escritorio.'}>{#snippet accion()}
              {#if enEscritorio}<BotonPagina tamano="fila" variante="suave" onclick={() => direccion?.focus()}>Escribir dirección</BotonPagina>{/if}
            {/snippet}</VacioPagina>
          {/if}
        </PaginaQuimera>
      {/if}
    </div>
  </div>
</section>

<style>
  .navegador { display:flex; flex-direction:column; height:100%; min-height:0; min-width:0; background:var(--hoy-fondo); font:14px/1.4 var(--sans); container-type:inline-size; }
  .cabecera { flex:none; padding:clamp(24px,7vh,68px) 24px 12px; display:grid; justify-items:center; gap:22px; }
  h1 { margin:0; font:700 clamp(38px,5.3cqi,62px)/1.04 var(--titulo); text-align:center; color:var(--hoy-titulo); }
  .herramientas { display:flex; align-items:center; gap:8px; width:min(100%,720px); min-width:0; }
  .navegacion { display:flex; align-items:center; gap:8px; flex:1; min-width:0; }
  .historial button { display:grid; place-items:center; width:30px; height:32px; border-radius:8px; }
  .historial button:hover { background:var(--hoy-fila); }
  .historial { display:flex; gap:2px; flex:none; }
  .direccion { display:flex; align-items:center; flex:1; min-width:0; border-radius:26px; background:var(--hoy-suave); }
  .direccion:has(input:focus-visible) { outline:2px solid var(--hoy-titulo); outline-offset:2px; }
  .direccion input { flex:1; min-width:0; min-height:50px; padding:0 20px; border:0; background:transparent; color:var(--txt); font:18px var(--sans); }
  .direccion input:focus-visible { outline:none; }
  .abierta .cabecera { padding:6px 10px; gap:0; }
  .abierta .herramientas { width:100%; flex-wrap:wrap; }
  .abierta .herramientas > :global(.boton-pagina) { padding-inline:8px; }
  .abierta .herramientas :global(nav) { flex:1 1 320px; max-width:48%; }
  .abierta .navegacion { flex:1 1 230px; }
  .abierta .navegacion :global(.boton-pagina) { padding-inline:8px; }
  .abierta .direccion input { min-height:32px; padding:0 12px; font-size:14px; }
  .aviso { display:flex; align-items:center; gap:8px; padding:6px 12px; color:var(--hoy-rojo-texto); font-size:14px; overflow-wrap:anywhere; }
  .cuerpo,.pagina { display:flex; min-width:0; min-height:0; flex:1; }
  .cuerpo { overflow:hidden; }
  .pagina { flex-direction:column; overflow:auto; background:var(--hoy-fondo); }
  .proyectos { display:grid; gap:8px; }
  .prueba { display:flex; gap:8px; align-items:center; flex-wrap:wrap; overflow-wrap:anywhere; }
  .inicio { display:grid; gap:12px; align-content:start; padding:12px; }
</style>
