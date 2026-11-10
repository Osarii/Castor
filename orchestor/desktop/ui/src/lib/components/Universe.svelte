<script>
  import { onMount } from 'svelte';
  import { listen } from '@tauri-apps/api/event';
  import ChevronRight from '@lucide/svelte/icons/chevron-right';
  import RefreshCw from '@lucide/svelte/icons/refresh-cw';
  import ArrowLeft from '@lucide/svelte/icons/arrow-left';
  import X from '@lucide/svelte/icons/x';
  import { Button } from './ui/button';
  import { Skeleton } from './ui/skeleton';
  import Estado from './Estado.svelte';
  import AgentDetail from './AgentDetail.svelte';
  import RunTimeline from './RunTimeline.svelte';
  import { obtenerAdaptador } from '../universo/source.js';
  import { inicio, navegar, nivelActual } from '../universo/navigation.js';
  import { nombreCorto } from '../universo/nombres.js';
  import { estadoServicios } from '../tauri-client.js';
  let { buscar = $bindable(false) } = $props();
  let universo = $state({ galaxias: [], ejemplo: false });
  let nav = $state(inicio());
  let run = $state(null);
  let loading = $state(true);
  let error = $state('');
  let query = $state('');
  let pagina = $state(0);
  let paso = $state(null);
  let salud = $state(null);
  let errorSalud = $state(false);
  let adapter;
  let revision = 0;
  const galaxia = $derived(universo.galaxias.find(g => g.id === nav.galaxia));
  const agente = $derived(run?.agentes.find(a => a.id === nav.agente));
  const nivel = $derived(nivelActual(nav));
  const encontrados = $derived(universo.galaxias.filter(g => g.nombre.toLocaleLowerCase('es').includes(query.toLocaleLowerCase('es'))));
  async function cargar() {
    loading = true; error = '';
    try { adapter ??= await obtenerAdaptador(); universo = await adapter.universo(); if (nav.run) await abrirRun(nav.run); }
    catch (e) { error = e.message || 'No se pudo consultar Fiber.'; }
    finally { loading = false; }
  }
  async function abrirRun(id) {
    const request = ++revision;
    nav = navegar(nav, 'sistema', id); run = null; paso = null; error = '';
    try { const value = await adapter.run(id); if (request === revision && nav.run === id) run = value; }
    catch(e) { if (request === revision) error = e.message; }
  }
  function abrir(id) {
    if (nivel === 'universo') { nav = navegar(nav,'galaxia',id); pagina = 0; }
    else if (nivel === 'galaxia') abrirRun(id);
    else if (nivel === 'sistema' && run?.agentes.some(a => a.id === id)) nav = navegar(nav,'agente',id);
  }
  function volver(destino = null) {
    revision++;
    if (destino === 'universo' || nivel === 'galaxia') { nav = inicio(); run = null; }
    else if (destino === 'galaxia' || nivel === 'sistema') { nav = navegar(nav,'galaxia',nav.galaxia); run = null; }
    else nav = navegar(nav,'sistema',nav.run);
    paso = null; pagina = 0;
  }
  onMount(() => {
    let disposed = false, unlisten, frame = 0, refreshing = false, dirty = false, poll;
    cargar();
    estadoServicios().then(value => { if (!disposed) salud = value; }).catch(() => { if (!disposed) errorSalud = true; });
    // Los eventos globales no llevan misión: releer evidencia, nunca atribuir su payload a un agente.
    async function actualizar() {
      if (!adapter) return;
      if (refreshing) { dirty = true; return; }
      refreshing = true;
      try {
        const value = await adapter.universo();
        if (!disposed) universo = value;
        const id = nav.run, request = revision;
        if (id) { const next = await adapter.run(id); if (!disposed && request === revision && nav.run === id) run = next; }
      } catch(e) { if (!disposed) error = e.message; }
      finally { refreshing = false; if (dirty && !disposed) { dirty = false; frame = requestAnimationFrame(actualizar); } }
    }
    if (window.__TAURI_INTERNALS__) listen('mision_evento', () => { cancelAnimationFrame(frame); frame = requestAnimationFrame(actualizar); }).then(fn => { if (disposed) fn(); else unlisten = fn; }).catch(e => { if (!disposed) error = e.message; });
    else poll = setInterval(() => { if (!document.hidden) actualizar(); }, 5000);
    return () => { disposed = true; revision++; cancelAnimationFrame(frame); clearInterval(poll); unlisten?.(); };
  });
</script>
<header class="universe-topbar">
  <nav class="breadcrumbs" aria-label="Ubicación">
    <button onclick={() => volver('universo')}>Lienzo</button>
    {#if galaxia}<ChevronRight size={14}/><button onclick={() => volver('galaxia')}>{nombreCorto(galaxia.nombre, 'Proyecto')}</button>{/if}
    {#if run}<ChevronRight size={14}/><button onclick={() => { nav = navegar(nav,'sistema',run.id); }}>{nombreCorto(run.nombre, 'Misión')}</button>{/if}
    {#if agente}<ChevronRight size={14}/><span>{agente.nombre}</span>{/if}
  </nav>
  <div class="top-actions">{#if universo.ejemplo}<span class="example-label">Datos de ejemplo · desarrollo</span>{/if}<span class="service-health" aria-label={errorSalud ? 'Salud de servicios no disponible' : !salud ? 'Consultando salud de servicios' : `Fiber ${salud.motor.estado}, Castor ${salud.castor.estado}, PC ${salud.pc.accesible ? 'accesible' : 'no accesible'}`} title={errorSalud ? 'Salud no disponible' : !salud ? 'Consultando servicios' : `Fiber: ${salud.motor.estado} · Castor: ${salud.castor.estado} · PC: ${salud.pc.accesible ? 'accesible' : 'no accesible'}`}><i class:healthy={salud?.motor?.estado === 'ok'}></i><i class:healthy={salud?.castor?.estado === 'ok'}></i><i class:healthy={salud?.pc?.accesible}></i></span><span class="readonly-label">Solo lectura</span><Button variant="ghost" aria-label="Actualizar lienzo" onclick={() => { cargar(); estadoServicios().then(value => { salud = value; errorSalud = false; }).catch(() => errorSalud = true); }} disabled={loading}><RefreshCw size={16}/></Button></div>
</header>
<div class="universe-workspace">
  <section class="universe-stage" aria-label="Lienzo de proyectos">
    <div class="stage-heading">
      <div><h1>{agente ? agente.nombre : run ? nombreCorto(run.nombre, 'Misión') : galaxia ? nombreCorto(galaxia.nombre, 'Proyecto') : 'Lienzo'}</h1><p>{run ? 'Agentes y evidencia de la misión.' : galaxia ? 'Cada run, su recorrido y su evidencia.' : 'Un lugar para ver cómo avanza todo.'}</p></div>
      {#if nav.galaxia}<Button variant="outline" onclick={() => volver()}><ArrowLeft size={16}/>Volver</Button>{/if}
    </div>
    {#if error}<div class="universe-error" role="alert"><strong>No se pudo actualizar el lienzo</strong><p>{error}</p><Button variant="outline" onclick={cargar}>Reintentar</Button></div>{/if}
    {#if loading}<div class="canvas-loading" role="status" aria-label="Cargando lienzo"><Skeleton class="h-20 w-60"/><Skeleton class="h-20 w-44"/><p>Consultando evidencia de Fiber…</p></div>
    {:else if !universo.galaxias.length && !error}<div class="canvas-empty"><h2>Tus proyectos aparecerán aquí</h2><p>Los proyectos registrados en Fiber aparecerán en este lienzo. Revisá el registro en Avanzado.</p></div>
    {:else if nav.run && !run}<div class="canvas-loading" role="status">Cargando evidencia del run…</div>
    {:else if galaxia && !nav.run && !galaxia.runs.length}<div class="canvas-empty"><h2>Proyecto sin misiones</h2><p>Este proyecto todavía no tiene runs registrados.</p></div>
    {:else}
      {#await import('./UniverseCanvas.svelte')}<div class="canvas-loading" role="status">Preparando el lienzo…</div>{:then module}<module.default {universo} {galaxia} {run} {agente} {paso} onopen={abrir} onback={volver}/>{:catch e}<p role="alert">No se pudo abrir el lienzo: {e.message}. Usá la lista lateral o Avanzado.</p>{/await}
    {/if}
    <div class="canvas-legend"><span><i class="legend-active"></i>En curso</span><span><i class="legend-success"></i>Verificado</span><span><i class="legend-warning"></i>Reparando</span><span><i class="legend-error"></i>Falló</span></div>
  </section>
  <aside class="context-panel" class:detail-panel={!!agente} aria-label={agente ? 'Detalle del agente' : 'Explorador accesible'}>
    {#if agente}<button class="detail-close" aria-label="Cerrar detalle" onclick={() => volver()}><X size={17}/></button>{#key agente.id}<AgentDetail {agente} {run}/>{/key}
    {:else if run}<h2>Flujo de la misión</h2><Estado valor={run.estado}/><details class="mission-prompt"><summary>Ver solicitud completa</summary><p>{run.nombre}</p></details><p>Los números coinciden con los cables del sistema.</p>
      <ol class="phase-list">{#each run.fases.slice(pagina * 40, pagina * 40 + 40) as fase (fase.id)}<li class:current={paso === fase.numero - 1}><button onclick={() => paso = fase.numero - 1}><span class="phase-number">{fase.numero}</span><span><strong>{fase.nombre}</strong><small>{fase.detalle}</small><Estado valor={fase.estado}/></span></button></li>{/each}</ol>
      {#if run.fases.length > 40}<div class="pager"><Button disabled={pagina === 0} onclick={() => pagina--}>Anterior</Button><Button disabled={(pagina + 1) * 40 >= run.fases.length} onclick={() => pagina++}>Siguiente</Button></div>{/if}
    {:else}<h2>{galaxia ? 'Misiones del proyecto' : 'Proyectos'}</h2><p>{galaxia ? 'Elegí una misión para ver sus agentes.' : `${universo.galaxias.length} proyectos en el lienzo.`}</p>
      {#each (galaxia ? galaxia.runs : universo.galaxias).slice(pagina * 40, pagina * 40 + 40) as item (item.id)}<button class="explorer-row" onclick={() => abrir(item.id)}><span>{nombreCorto(item.nombre, galaxia ? 'Misión' : 'Proyecto')}<small>{galaxia ? 'Misión registrada' : `${item.runs.length} runs registrados`}</small>{#if galaxia}<Estado valor={item.estado}/>{/if}</span><ChevronRight size={16}/></button>{/each}
      {#if (galaxia ? galaxia.runs : universo.galaxias).length > 40}<div class="pager"><Button disabled={pagina === 0} onclick={() => pagina--}>Anterior</Button><span>{pagina + 1}</span><Button disabled={(pagina + 1) * 40 >= (galaxia ? galaxia.runs : universo.galaxias).length} onclick={() => pagina++}>Siguiente</Button></div>{/if}
    {/if}
    <div class="rules-note"><h3>Reglas del sistema</h3><p>Claude orquesta y audita de forma independiente. Codex y Antigravity implementan.</p><button disabled>Configurar roles · V2</button><p>Antigravity como auditor: no validado. Claude como implementador: no permitido en modo por fases.</p><p>Código de operador y aprobación humana obligatorios. Integrar siempre es decisión humana.</p></div>
  </aside>
</div>
{#if run}{#key run.id}<RunTimeline {run} bind:paso/>{/key}{:else}<footer class="universe-footer"><span>Arrastrá para explorar · Acercá para descubrir</span><span>Lienzo / {nivel === 'universo' ? 'Todos los proyectos' : galaxia?.nombre}</span></footer>{/if}
{#if buscar}{#await import('./ui/dialog')}<p role="status">Abriendo búsqueda…</p>{:then Dialog}<Dialog.Root bind:open={buscar}><Dialog.Content class="command-dialog"><Dialog.Header><Dialog.Title>Buscar un proyecto</Dialog.Title><Dialog.Description>Entrá a un proyecto por su nombre.</Dialog.Description></Dialog.Header><input aria-label="Nombre del proyecto" placeholder="Buscar proyecto…" bind:value={query}/><div class="search-results">{#each encontrados.slice(0,40) as g (g.id)}<button class="explorer-row" onclick={() => { nav = navegar(nav,'galaxia',g.id); run=null; revision++; pagina=0; buscar=false; }}>{nombreCorto(g.nombre, 'Proyecto')}<ChevronRight size={16}/></button>{:else}<p>No hay proyectos con ese nombre.</p>{/each}</div></Dialog.Content></Dialog.Root>{:catch e}<p role="alert">No se pudo abrir la búsqueda: {e.message}</p>{/await}{/if}
