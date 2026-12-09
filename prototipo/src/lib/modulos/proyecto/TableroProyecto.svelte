<script module lang="ts">
  const paginasPorProyecto = new Map<string, { pagina: number; filtro: FiltroTablero | null }>();
</script>

<script lang="ts">
  import { a, apertura, aparecer, cancelar, duraciones, progreso, segmentado } from '$lib/ui/movimiento';
  import Confirmacion, { marcarConfirmacion, type MarcaConfirmacion } from '$lib/ui/Confirmacion.svelte';
  import { plegable } from '$lib/ui/transicion';
  const formularioId = $props.id();
  import { usarNavegacion } from '$lib/estado/navegacion.svelte';
  const { nav, irTarea } = usarNavegacion();
  import { abrirDesdeFila } from './movimientoProyecto';

  import { onMount, tick, untrack } from 'svelte';
  import { SvelteSet } from 'svelte/reactivity';
  import { tareasVisibles, cargarTareas, tareasUI, abrirPestanaTarea } from '$lib/estado';
  import { type EstadoTarjeta, type PestanaTarea } from '$lib/estado/tareasModelo';
  import { servicioObjetivos } from '$lib/servicios/objetivos';
  import type { Proyecto } from '$lib/tipos';
  import Icono from '$lib/ui/Icono.svelte';

  import PortadaApp from '$lib/ui/PortadaApp.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import PreparacionProyecto from './PreparacionProyecto.svelte';
  import ActividadFila from './ActividadFila.svelte';
  import { contarTareas, estadosFase, faseViva, filtrarTareas, filtrosTablero, motivoLegible, mostrarCriterio, paginaTablero, type FiltroTablero } from './tableroModelo';
  import { causaNoCompletada } from '../persistente/clasificadorFalloModelo';

  let { proyecto, repo = '', nuevaTarea, avances }: {
    proyecto: Proyecto; repo?: string; nuevaTarea: (criterio?: string) => void;
    avances: Map<string, number>;
  } = $props();
  type Nota = { id: string; texto: string };
  type Paso = { id: string; texto: string; hecho: boolean };
  // Se conservan las tarjetas de kanban guardadas antes para no perder datos, aunque ya no se muestran.
  let notas = $state<Nota[]>([]), pasos = $state<Paso[]>([]);
  let kanban: unknown[] = [];
  let nuevoPaso = $state(''), error = $state(''), continuando = $state('');
  let confirmada = $state.raw<{ id: string; marca: MarcaConfirmacion }>();
  let recuperando = $state('');
  const tareas = $derived(tareasVisibles().filter((t) => t.proyecto.id === proyecto.id));
  const atencion = $derived(tareas.find(t => t.estado === 'error') ?? tareas.find(t => t.estado === 'necesita'));
  const causaAtencion = $derived.by(() => {
    if (!atencion) return '';
    const fallida = atencion.objetivo.tareas.find(f => ['fallida', 'fallida_auditoria', 'bloqueada', 'parcial'].includes(f.estado));
    return (fallida && causaNoCompletada(fallida)) || estados[atencion.estado];
  });
  const conteos = $derived(contarTareas(tareas));
  const filtros = Object.keys(filtrosTablero) as FiltroTablero[];
  const paginaGuardada = untrack(() => paginasPorProyecto.get(proyecto.id));
  let filtro = $state<FiltroTablero | null>(paginaGuardada?.filtro ?? null);
  let expansionConPuntero = $state(false);
  function rotarFila(nodo: HTMLElement, abierta: boolean) {
    nodo.style.transform = `rotate(${abierta ? 90 : 0}deg)`;
    return {
      update(siguiente: boolean) {
        a(nodo, { rotar: siguiente ? 90 : 0 }, { curva: 'resorte', dur: expansionConPuntero ? duraciones.control : 0 });
      },
      destroy() { cancelar(nodo); },
    };
  }
  let expandida = $state<string | null>(null);
  const filas = $derived(filtrarTareas(tareas, filtro && conteos[filtro] ? filtro : null));
  let pagina = $state(paginaGuardada?.pagina ?? 0);
  const { cantidad: cantidadPaginas, actual, filas: filasVisibles } = $derived(paginaTablero(filas, pagina));
  $effect(() => { paginasPorProyecto.set(proyecto.id, { pagina: actual, filtro }); });
  $effect(() => {
    if (filtro && !conteos[filtro]) filtro = null;
    if (expandida && !filas.some(t => t.id === expandida)) expandida = null;
  });
  const iconos = { necesita: 'mano', trabajando: 'play', hecha: 'check', error: 'cerrar', dormida: 'reloj' } as const;
  const acciones = [
    { pestana: 'fases', etiqueta: 'Revisar fases' },
    { pestana: 'diff', etiqueta: 'Ver cambios' },
    { pestana: 'chat', etiqueta: 'Abrir chat' },
  ] as const;
  const principal = { necesita: 0, hecha: 1, trabajando: 2, error: 0, dormida: 0 };
  const estados: Record<EstadoTarjeta, string> = {
    necesita: 'Te necesita', trabajando: 'Trabajando', hecha: 'Terminada', error: 'Con problemas', dormida: 'En pausa',
  };
  const criteriosAbiertos = new SvelteSet<string>();
  const criteriosLargos = new SvelteSet<string>();
  const clave = $derived(`castor:tablero:${proyecto.id}`);
  const nota = $derived(notas[0]?.texto ?? '');

  let temporizadorGuardado: ReturnType<typeof setTimeout> | null = null;
  let guardadoPendiente = false;
  onMount(() => {
    try { const datos = JSON.parse(localStorage.getItem(clave) ?? '{}'); notas = datos.notas ?? []; pasos = datos.pasos ?? []; kanban = datos.kanban ?? []; }
    catch { /* Sin datos guardados: notas vacías. */ }
    return () => guardarSiPendiente();
  });
  function cancelarGuardadoPendiente() {
    if (temporizadorGuardado !== null) {
      clearTimeout(temporizadorGuardado);
      temporizadorGuardado = null;
    }
    guardadoPendiente = false;
  }
  function guardar() {
    cancelarGuardadoPendiente();
    try { localStorage.setItem(clave, JSON.stringify({ notas: $state.snapshot(notas), pasos: $state.snapshot(pasos), kanban })); }
    catch { error = 'No se pudieron guardar las notas en este equipo.'; }
  }
  function guardarSiPendiente() {
    if (guardadoPendiente) guardar();
  }
  function programarGuardado() {
    if (temporizadorGuardado !== null) clearTimeout(temporizadorGuardado);
    guardadoPendiente = true;
    temporizadorGuardado = setTimeout(guardar, 300);
  }
  function escribirNota(texto: string) {
    notas = notas.length ? [{ ...notas[0], texto }, ...notas.slice(1)] : [{ id: crypto.randomUUID(), texto }];
    programarGuardado();
  }
  function agregarPaso() { if (nuevoPaso.trim()) { pasos = [...pasos, { id: crypto.randomUUID(), texto: nuevoPaso.trim(), hecho: false }]; nuevoPaso = ''; guardar(); } }
  function quitarPaso(id: string) { pasos = pasos.filter((p) => p.id !== id); guardar(); }
  function abrir(id: string, pestana: PestanaTarea, evento: MouseEvent) {
    abrirDesdeFila(nav, id, evento);
    abrirPestanaTarea(id);
    irTarea(proyecto.id, id, pestana);
  }
  function medirCriterio(nodo: HTMLElement, { id }: { id: string; texto: string }) {
    let vigente = true;
    function medir() {
      if (!vigente || criteriosAbiertos.has(id)) return;
      if (nodo.scrollHeight > nodo.clientHeight) criteriosLargos.add(id);
      else criteriosLargos.delete(id);
    }
    const observador = new ResizeObserver(medir);
    observador.observe(nodo);
    return {
      update() { void tick().then(medir); },
      destroy() { vigente = false; observador.disconnect(); criteriosLargos.delete(id); criteriosAbiertos.delete(id); },
    };
  }
  function ajustarNota(nodo: HTMLTextAreaElement, _nota: string) {
    let vigente = true, ancho = -1;
    function ajustar() {
      if (!vigente) return;
      nodo.style.height = 'auto';
      nodo.style.height = `${nodo.scrollHeight + nodo.offsetHeight - nodo.clientHeight}px`;
    }
    const observador = new ResizeObserver(([entrada]) => {
      if (ancho === entrada.contentRect.width) return;
      ancho = entrada.contentRect.width;
      ajustar();
    });
    observador.observe(nodo);
    ajustar();
    return {
      update() { void tick().then(ajustar); },
      destroy() { vigente = false; observador.disconnect(); },
    };
  }
  function tecladoFila(fila: HTMLElement, id: string) {
    function cerrar(e: KeyboardEvent) {
      if (e.key !== 'Escape' || e.defaultPrevented || expandida !== id) return;
      e.preventDefault();
      expansionConPuntero = false;
      expandida = null;
      fila.querySelector<HTMLButtonElement>('.t')?.focus();
    }
    fila.addEventListener('keydown', cerrar);
    return { destroy: () => fila.removeEventListener('keydown', cerrar) };
  }
  async function continuar(id: string) {
    continuando = id; error = '';
    try {
      await servicioObjetivos.continuar(id, true);
      confirmada = { id, marca: marcarConfirmacion() };
      await cargarTareas(true);
    }
    catch (e) { error = e instanceof Error ? e.message : String(e); }
    finally { continuando = ''; }
  }
  async function recuperar(id: string, faseId: string, reanudar: boolean) {
    if (!reanudar && !window.confirm('Se volverán a comprobar el checkpoint, HEAD y la auditoría de esta entrega sin iniciar agentes. ¿Recuperar última entrega?')) return;
    recuperando = `${id}:${faseId}`; error = '';
    try {
      if (reanudar) await servicioObjetivos.reanudarFase(id, faseId);
      else await servicioObjetivos.recuperarUltima(id, faseId);
      await cargarTareas(true);
    }
    catch (e) { error = e instanceof Error ? e.message : String(e); }
    finally { recuperando = ''; }
  }
</script>

<section class="tablero" class:sin-tareas={!tareas.length} aria-label={`Proyecto ${proyecto.nombre}`}>

  {#if tareas.length}
    <PortadaApp
      aviso={atencion ? { titulo: atencion.titulo, detalle: causaAtencion, error: atencion.estado === 'error',
        accion: 'Revisar tarea', abrir: e => abrir(atencion.id, 'fases', e) } : undefined}
      metricas={[
        { etiqueta: 'En curso', valor: conteos.trabajando },
        { etiqueta: 'Te necesitan', valor: conteos.necesita },
        { etiqueta: 'Terminadas', valor: conteos.hecha, progreso: conteos.hecha / tareas.length },
      ]} />
  {/if}

  {#if filtros.some(estado => conteos[estado])}
    <div class="filtros" role="group" use:segmentado={filtro} aria-label="Filtrar tareas por estado">
      {#each filtros as estado (estado)}
        {#if conteos[estado]}
          <button class="pildora-vista" data-estado={estado} aria-pressed={filtro === estado}
            onclick={() => { filtro = filtro === estado ? null : estado; pagina = 0; }}>
            {conteos[estado]} {filtrosTablero[estado][conteos[estado] === 1 ? 0 : 1]}
          </button>
        {/if}
      {/each}
    </div>
  {/if}

  {#if !tareas.length}
    <div class="vacio">
      <Icono nombre="maletin" />
      <p>Todavía no hay tareas.</p>
    </div>
  {/if}
  <div class="columnas">
    <section class="tareas" aria-label="Tareas del proyecto">
      <PreparacionProyecto {repo} dependenciasLegadas={false} />
      {#if error}<EstadoVacio tipo="error" titulo="No se pudo completar la acción"><details use:plegable><summary>Ver detalle</summary><pre>{error}</pre></details></EstadoVacio>{/if}
      {#if tareas.length}
        <h3 class="etiqueta">Tareas</h3>
        <ul class="tarjeta filas" role="list">
          {#each filasVisibles as t (t.id)}
            {@const fases = t.objetivo.tareas}
            {@const viva = faseViva(fases, t.estado)}
            {@const mision = t.estado === 'trabajando' ? fases[viva]?.mision : null}
            {@const actual = viva >= 0 ? viva : t.estado === 'hecha' ? fases.length - 1 : fases.findIndex(fase => fase.estado !== 'verificada' && fase.estado !== 'descartada')}
            {@const indiceFase = actual >= 0 ? actual : fases.length - 1}
            {@const resumen = [fases.length ? `Fase ${indiceFase + 1} de ${fases.length}` : '', estados[t.estado], fases[indiceFase]?.agentes?.join(', ') || t.agente].filter(Boolean).join(' · ')}
            {@const accionPrincipal = acciones[principal[t.estado]]}
            {@const puedeSeguir = t.objetivo.pausado && !t.objetivo.cancelado && !t.objetivo.vencido}
            {@const recuperables = fases.filter((fase) => (fase.estado === 'parcial' || fase.estado === 'fallida') && fase.checkpoint)}
            {@const panelId = `${formularioId}-fases-${t.id}`}
            <li class="fila" data-estado={t.estado} data-origen-tarea={t.id} use:tecladoFila={t.id}>
              <div class="fila-cabecera">
                <button class="t" aria-expanded={expandida === t.id} aria-controls={panelId}
                  onclick={(e) => { expansionConPuntero = e.detail > 0; expandida = expandida === t.id ? null : t.id; }}>
                  <span class="estado-tarea"><Icono nombre={iconos[t.estado]} /></span>
                  <span class="texto-tarea">
                    <strong title={t.titulo}>{t.titulo}</strong>
                    <span class="progreso">
                      {#if fases.length > 1}
                        <span class="barras" aria-hidden="true">
                          {#each fases as fase, i (fase.id)}
                            <span class="barra">
                              <span class="relleno-progreso" class:viva={i === viva}
                                use:progreso={{ id: JSON.stringify([t.id, fase.id]), valores: avances, valor: Number(fase.estado === 'verificada' || i === viva) }}></span>
                            </span>
                          {/each}
                        </span>
                      {/if}
                      <small title={resumen}>{resumen}</small>
                    </span>
                  </span>
                  <code class="identificador" title={t.id}>{t.id.slice(0, 8)}</code>
                  <span class="chevron-fila" aria-hidden="true" use:rotarFila={expandida === t.id}><Icono nombre="sig" /></span>
                </button>
                {#if expandida !== t.id}
                  <button class="control-vista accion-fila" onclick={(evento) => abrir(t.id, accionPrincipal.pestana, evento)}>{accionPrincipal.etiqueta}</button>
                {/if}
                {#if confirmada?.id === t.id}{#key confirmada.marca}<Confirmacion marca={confirmada.marca} mensaje="Continuación confirmada" />{/key}{/if}
                {#if puedeSeguir || recuperables.length}
                  <details class="acciones-tarea" use:plegable={{ popover: true }}>
                    <summary class="control-vista icono-vista" title="Acciones de la tarea" aria-label={`Acciones de ${t.titulo}`}><Icono nombre="ordenar" /></summary>
                    <div class="acciones-disponibles">
                      {#if puedeSeguir}<button class="b" disabled={!!continuando} title="Inicia agentes y gasta cuota" onclick={() => void continuar(t.id)}><Icono nombre="play" />{continuando === t.id ? 'Reanudando…' : 'Reanudar proyecto'}</button>{/if}
                      {#each recuperables as fase (fase.id)}
                        <button class="b" aria-label={`${fase.estado === 'fallida' ? 'Reanudar fase' : 'Recuperar última entrega'} ${fase.criterio || fase.id}`} disabled={!!recuperando} onclick={() => void recuperar(t.id, fase.id, fase.estado === 'fallida')}>
                          <Icono nombre="play" />{recuperando === `${t.id}:${fase.id}` ? 'Recuperando…' : fase.estado === 'fallida' ? 'Reanudar fase' : 'Recuperar última entrega'}
                        </button>
                      {/each}
                    </div>
                  </details>
                {/if}
              </div>
              <div id={panelId} hidden={expandida !== t.id}>
                {#if expandida === t.id}
                  <div class="detalle" use:aparecer={{ ...apertura, dur: expansionConPuntero ? apertura.dur : 0 }}>
                    {#if mision}<ActividadFila {mision} />{/if}
                    {#if fases.length}
                      <ol class="fases" role="list">
                        {#each fases as fase, i (fase.id)}
                          {@const [simbolo, etiqueta] = estadosFase[fase.estado]}
                          {@const criterioId = `${panelId}-criterio-${i}`}
                          {@const criterioAbierto = criteriosAbiertos.has(criterioId)}
                          <li data-fase={fase.estado}>
                            <span class="simbolo" aria-hidden="true">{simbolo}</span>
                            <div>
                              <strong>Fase {i + 1}</strong>
                              <small>{etiqueta}{fase.agentes?.length ? ` · ${fase.agentes.join(', ')}` : ''}</small>
                              {#if mostrarCriterio(t.titulo, fase.criterio)}
                                <p id={criterioId} class="criterio" class:recortado={!criterioAbierto}
                                  use:medirCriterio={{ id: criterioId, texto: fase.criterio }}>{fase.criterio}</p>
                                {#if criterioAbierto || criteriosLargos.has(criterioId)}
                                  <button class="control-vista texto-detalle" aria-expanded={criterioAbierto} aria-controls={criterioId}
                                    onclick={() => criterioAbierto ? criteriosAbiertos.delete(criterioId) : criteriosAbiertos.add(criterioId)}>{criterioAbierto ? 'Ver menos' : 'Ver más'}</button>
                                {/if}
                              {/if}
                              {#if fase.motivo?.trim()}
                                <p class="motivo">{motivoLegible(fase.motivo)}</p>
                                <details use:plegable>
                                  <summary class="texto-detalle">Ver detalle</summary>
                                  <pre>{fase.motivo}</pre>
                                </details>
                              {/if}
                            </div>
                          </li>
                        {/each}
                      </ol>
                    {:else}
                      <p>Esta tarea todavía no tiene fases.</p>
                    {/if}
                    <div class="enlaces-tarea">
                      {#each acciones as accion (accion.pestana)}
                        {#if accion === accionPrincipal}
                          <button class="control-vista" onclick={(evento) => abrir(t.id, accion.pestana, evento)}>{accion.etiqueta}</button>
                        {:else}
                          <button class="control-vista" onclick={(evento) => abrir(t.id, accion.pestana, evento)}>{accion.etiqueta}</button>
                        {/if}
                      {/each}
                    </div>
                  </div>
                {/if}
              </div>
            </li>
          {/each}
        </ul>
        {#if cantidadPaginas > 1}
          <div class="filtros" role="group" aria-label="Páginas de tareas">
            <button class="control-vista" disabled={actual === 0} onclick={() => pagina = actual - 1}>Anterior</button>
            <span role="status">{actual + 1} de {cantidadPaginas}</span>
            <button class="control-vista" disabled={actual + 1 === cantidadPaginas} onclick={() => pagina = actual + 1}>Siguiente</button>
          </div>
        {/if}
      {/if}
    </section>

    <aside class="lateral" aria-label="Notas y pendientes">
      <label class="etiqueta" for={`${formularioId}-nota-proyecto`}>Notas</label>
      <div class="tarjeta cuaderno">
        <textarea id={`${formularioId}-nota-proyecto`} value={nota} use:ajustarNota={nota} oninput={(e) => escribirNota(e.currentTarget.value)} onblur={guardarSiPendiente} placeholder="Acuerdos con el cliente, accesos, ideas…" rows="3"></textarea>
        <div class="bloque">
          <span class="etiqueta-notas">Pendientes {#if pasos.length}<span class="cnt">{pasos.filter((p) => p.hecho).length}/{pasos.length}</span>{/if}</span>
          {#each pasos as paso (paso.id)}
            <div class="paso" class:hecho={paso.hecho}>
              <label><input type="checkbox" bind:checked={paso.hecho} onchange={guardar} /><span>{paso.texto}</span></label>
              <button class="control-vista crear" aria-label={`Crear tarea de ${paso.texto}`} onclick={() => nuevaTarea(paso.texto)}>Crear tarea</button>
              <button class="quitar" aria-label={`Quitar ${paso.texto}`} onclick={() => quitarPaso(paso.id)}><Icono nombre="cerrar" /></button>
            </div>
          {/each}
          <form class="entrada" onsubmit={(e) => { e.preventDefault(); agregarPaso(); }}><Icono nombre="mas" /><input bind:value={nuevoPaso} aria-label="Nuevo pendiente" placeholder="Añadir pendiente y Enter" /></form>
        </div>
        <p class="ayuda">Se guardan solo en este equipo.</p>
      </div>
    </aside>
  </div>
</section>

<style>
  .tablero { display:grid; gap:16px; align-content:start; min-width:0; padding:var(--espacio-vista); }
  .sin-tareas { min-height:100%; grid-template-rows:minmax(10rem,1fr) auto; }
  .sin-tareas .vacio { align-self:center; }
  .filtros { display:flex; flex-wrap:wrap; gap:6px; }
  .filtros button { min-height:28px; padding-inline:9px; border:1px solid var(--linea); }
  .filtros button[aria-pressed="true"] { color:var(--estado); border-color:currentColor; background:color-mix(in srgb, var(--estado) 15%, transparent); }
  .columnas { display:grid; grid-template-columns:minmax(0, 1fr) minmax(248px, 32%); gap:16px; align-items:start; }
  .etiqueta { display:block; margin:0 0 6px; color:var(--txt3); font-size:var(--f-etiqueta); font-weight:650; }
  .tarjeta { border:1px solid var(--linea); border-radius:var(--r-tarjeta); background:var(--tarjeta-vidrio); }
  .tareas, .lateral { min-width:0; }
  pre { white-space:pre-wrap; overflow-wrap:anywhere; }
  .cnt { font:500 var(--f-etiqueta) var(--mono); color:var(--txt3); }
  .filas, .fases { margin:0; padding:0; list-style:none; }
  .fila + .fila { border-top:1px solid var(--linea); }
  [data-estado="necesita"] { --estado:var(--atn); }
  [data-estado="trabajando"] { --estado:var(--ok); }
  [data-estado="error"] { --estado:var(--rojo); }
  [data-estado="hecha"] { --estado:var(--ok); }
  [data-estado="dormida"] { --estado:var(--txt3); }
  .accion-fila { background:transparent; box-shadow:none; border-color:transparent; color:var(--txt2); }
  .accion-fila:hover { color:var(--txt); background:var(--hover); }
  .fila-cabecera { display:flex; align-items:center; flex-wrap:wrap; padding-inline:6px; }
  .fila:hover, .fila:focus-within { background:var(--hover-vista); border-radius:11px; }
  .identificador { color:var(--txt3); font:var(--f-etiqueta) var(--mono); }
  .chevron-fila { display:grid; place-items:center; flex:none; margin-left:auto; }
  .t { display:flex; flex:1; align-items:center; min-width:0; min-height:50px; gap:10px; padding:6px; border-radius:8px; text-align:left; }
  .estado-tarea { display:grid; place-items:center; flex:none; width:30px; height:30px; border-radius:9px; color:var(--estado); background:color-mix(in srgb, var(--estado) 16%, transparent); }
  .estado-tarea :global(.ic) { width:16px; height:16px; }
  .texto-tarea { display:grid; gap:3px; flex:1; min-width:0; line-height:1.25; }
  .texto-tarea :is(strong, small) { overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  .texto-tarea strong { font-weight:600; }
  .progreso { display:flex; min-width:0; align-items:center; gap:6px; }
  .progreso small { color:var(--txt3); font-size:var(--f-sec); }
  .barras { display:flex; flex-wrap:wrap; flex:none; gap:3px; max-width:45%; }
  .barra { flex:none; width:18px; height:4px; border-radius:2px; overflow:hidden; background:color-mix(in srgb, var(--txt3) 62%, var(--panel)); }
  .barra .relleno-progreso { background:var(--progreso-tinta); }
  .barra .viva { background:var(--estado); }
  .acciones-tarea { flex:none; }
  .acciones-tarea[open] { display:flex; flex-basis:100%; padding-bottom:6px; }
  .acciones-tarea summary { list-style:none; cursor:default; }
  .acciones-tarea summary::-webkit-details-marker { display:none; }
  .acciones-disponibles, .enlaces-tarea { display:flex; flex-wrap:wrap; gap:4px; }
  .detalle { margin:0 12px 10px 52px; padding-top:8px; border-top:1px solid var(--linea); }
  .detalle p { margin:0; color:var(--txt3); }
  .fases { display:grid; gap:7px; }
  .fases li { display:grid; grid-template-columns:14px minmax(0, 1fr); gap:5px; font-size:var(--f-sec); overflow-wrap:anywhere; }
  .fases small { display:block; color:var(--txt3); font-size:inherit; }
  .simbolo { color:var(--estado, var(--txt3)); }
  .fases li[data-fase] { --estado:var(--txt3); }
  .fases li:is([data-fase="en_curso"], [data-fase="verificada"]) { --estado:var(--ok); }
  .fases li:is([data-fase="esperando_aprobacion"], [data-fase="bloqueada"]) { --estado:var(--atn); }
  .fases li[data-fase="fallida"] { --estado:var(--rojo); }
  .enlaces-tarea { margin-top:8px; gap:6px; }
  .detalle :is(.criterio, .motivo) { margin-top:3px; color:var(--txt); }
  .criterio { white-space:pre-wrap; line-height:1.45; }
  .criterio.recortado { display:-webkit-box; -webkit-box-orient:vertical; -webkit-line-clamp:2; line-clamp:2; overflow:hidden; }
  .detalle .texto-detalle { min-height:0; padding:3px 0; color:var(--txt2); text-decoration:underline; cursor:default; }
  .fases pre { margin:3px 0 0; font:var(--f-etiqueta)/1.45 var(--mono); user-select:text; }
  .vacio { display:grid; justify-items:center; gap:8px; padding:22px 12px; text-align:center; color:var(--txt3); }
  .vacio p { margin:0; }
  .cuaderno { display:grid; gap:12px; padding:10px; }
  @container proyecto (max-width:720px) {
    .columnas { grid-template-columns:minmax(0, 1fr); }
  }
  @container proyecto (max-width:420px) {
    .progreso { flex-wrap:wrap; }
    .barras { max-width:100%; }
  }
  @media (any-pointer:coarse) {
    .paso label, .filtros button { min-height:44px; }
  }
  .bloque { display: grid; gap: 6px; }
  .etiqueta-notas { font-size:var(--f-etiqueta); font-weight:650; color:var(--txt3); display: flex; align-items: center; gap: 6px; }
  textarea { width: 100%; padding: 8px 10px; border: 1px solid var(--linea2); border-radius: var(--r-panel); background: var(--campo); color: var(--txt); font: var(--f-base)/1.5 var(--sans); min-height: calc(4.5em + 18px); max-height: calc(12em + 18px); resize:none; user-select: text; }
  textarea:focus-visible { outline-offset:1px; }
  textarea::placeholder { color: var(--txt3); }
  .paso { display: flex; align-items: center; gap: 4px; min-height: 26px; border-radius: var(--r-control); }
  .paso label { flex: 1; min-width: 0; display: flex; align-items: center; gap: 8px; font-size: var(--f-base); }
  .paso label span { overflow-wrap: anywhere; }
  .paso.hecho label span { color: var(--txt3); text-decoration: line-through; }
  .paso input { margin: 0; }
  .quitar { width: 22px; min-height: 1.75rem;max-width:100%;overflow-wrap:anywhere; display: grid; place-items: center; border-radius: 4px; color: var(--txt3); opacity: 0; }
  .paso:hover .quitar, .quitar:focus-visible { opacity: 1; }
  .quitar:hover { background: var(--hover); color: var(--txt); }
  .quitar :global(.ic) { width: 13px; height: 13px; }
  .entrada { height: var(--h-control); }
  .entrada :global(.ic) { width: 14px; height: 14px; }
  .ayuda { margin: 0; }
  .tablero .crear { min-height:28px; padding-inline:5px; }
  @media (hover:hover) and (pointer:fine) {
    .crear { opacity:0; }
    .paso:hover .crear, .paso:focus-within .crear { opacity:1; }
  }
  @media (any-pointer:coarse) {
    .tablero .crear, .quitar { min-height:44px; opacity:1; }
    .quitar { width:44px; }
  }
</style>
