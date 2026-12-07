<script lang="ts">
  import EvidenciaPortadaFase from '$lib/modulos/persistente/EvidenciaPortadaFase.svelte';
  import { AREAS_FASE } from '$lib/modulos/persistente/planFasesModelo';
  import ReauditarFase from '$lib/modulos/persistente/ReauditarFase.svelte';
  import { faseConAuditoriaIncompleta } from '$lib/modulos/persistente/auditoriaModelo';
  import { regresarAlOrigen, tomarOrigenVista } from './movimientoProyecto';
  import { despuesDePintar } from '$lib/ui/movimiento/cuadro';
  import { alternarMovimiento, borde, menu, cancelar, desde, duraciones, relleno } from '$lib/ui/movimiento';
  import { fundidoReducido, sentidoPestana } from '$lib/ui/movimiento/movimientoModelo';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { modalNativo, plegable } from '$lib/ui/transicion';
  import { usarNavegacion } from '$lib/estado/navegacion.svelte';
  const { nav, irPestana, irProyecto, irSeccion } = usarNavegacion();

  import { buscarProyecto, chats, tareasUI, tareasVisibles, marcarVista, recordarPestana } from '$lib/estado';
  import Icono from '$lib/ui/Icono.svelte';
  import { marcarConfirmacion, type MarcaConfirmacion } from '$lib/ui/Confirmacion.svelte';
  import PestanasSeccion from '$lib/ui/PestanasSeccion.svelte';
  import PortadaApp from '$lib/ui/PortadaApp.svelte';
  import AvisoHuellaTarea from './AvisoHuellaTarea.svelte';
  import type { NombreIcono } from '$lib/iconos';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import { pestanasProyecto } from '$lib/modulos/registro';
  import { getContext, tick, untrack } from 'svelte';
  import { abrirTerminalHumana } from '$lib/modulos/terminal/servicio';
  let errorTerminal = $state('');
  async function terminal(e: Event) {
    try { await abrirTerminalHumana(e, { repo: contextoReal?.repo }); errorTerminal = ''; }
    catch (e) { errorTerminal = String(e); }
  }
  let herramienta = $state<HerramientaTarea | null>(null);
  let herramientaConPuntero = false;
  const avances = new Map<string, number>();
  let comentariosPasados = $state.raw<{ tarea: string; marca: MarcaConfirmacion }>();
  const tituloHerramienta = $props.id();
  const visible = getContext<() => boolean>('quimera:seccion-visible') ?? (() => true);
  function abrirHerramienta(id: HerramientaTarea, evento: MouseEvent) {
    herramientaConPuntero = evento.detail > 0;
    herramienta = id;
  }
  function cerrarHerramienta(conPuntero = false) {
    herramientaConPuntero = conPuntero;
    herramienta = null;
  }
  import TableroProyecto from './TableroProyecto.svelte';
  import MenuProyecto from './MenuProyecto.svelte';
  import EtiquetaRodante from '$lib/ui/botones/EtiquetaRodante.svelte';
  import { gitProyecto } from '$lib/estado/gitProyecto.svelte';
  import { numeroCR } from '$lib/shell/navegacionModelo';
  import { invoke } from '@tauri-apps/api/core';
  import { enTauri } from '$lib/util/tauri';
  import NuevaTarea from '$lib/layout/NuevaTarea.svelte';
  let criterioNueva = $state<string | null>(null);
  let modoCodigo = $state<'archivos' | 'cambios'>('archivos');
  function nuevaTarea(criterio = '') { criterioNueva = criterio; }
  function verCambios(e: MouseEvent) { modoCodigo = 'cambios'; cambiar('codigo', e); }
  import ChatTarea from '../chat/ChatTarea.svelte';
  import CorridaDetenida from '../persistente/CorridaDetenida.svelte';
  import PreparacionProyecto from './PreparacionProyecto.svelte';
  import TarjetaAprobacion from '$lib/shell/TarjetaAprobacion.svelte';
  import { decisionTarea, herramientasTarea, numeroFase, type HerramientaTarea } from './tareaInterior';

  const idProyecto = untrack(() => nav.proyecto ?? '');
  const idTarea = untrack(() => nav.tarea);
  const proyecto = $derived(buscarProyecto(idProyecto));
  const { origen } = untrack(() => tomarOrigenVista(nav, idTarea ?? idProyecto, !!idTarea));
  const contextoReal = $derived.by(() => { if (!proyecto) return null; const c = chats.contextos[proyecto.id]; return { repo: proyecto.repo || c?.repo || "", base_commit: proyecto.base_commit || c?.base_commit || "", archivos: c?.archivos_codigo ?? [], pruebas: c?.archivos_pruebas ?? [], test_command: c?.test_command || "" }; });
  const git = $derived(gitProyecto[idProyecto]);
  const repoGit = $derived(contextoReal?.repo);
  const cantidadTareas = $derived(tareasVisibles().filter(t => t.proyecto.id === idProyecto).length);
  $effect(() => {
    const repo = repoGit;
    if (idTarea || !repo || !enTauri()) return;
    let vigente = true;
    const cancelarLectura = despuesDePintar(() => {
      void invoke<NonNullable<typeof git>>('estado_git', { repo })
        .then(res => { if (vigente) gitProyecto[idProyecto] = res; })
        .catch(() => { if (vigente) gitProyecto[idProyecto] = null; });
    });
    return () => { vigente = false; cancelarLectura(); };
  });
  const tarea = $derived(tareasUI.objetivos.find((o) => o.id === idTarea));
  const decision = $derived(tarea ? decisionTarea(tarea) : null);

  $effect(() => { if (visible() && nav.tarea && tarea) marcarVista(nav.tarea); });
  const iconosPestana: Record<string, NombreIcono> = { chat: 'chat', fases: 'onda', diff: 'notas', diseno: 'mosaico', codigo: 'codigo' };
  let portadaTarea = $state(untrack(() => !!idTarea && nav.pestana === 'chat'));
  const faseAuditoria = $derived(tarea && !tarea.cancelado ? faseConAuditoriaIncompleta(tarea.tareas) : undefined);
  const faseConError = $derived(tarea?.tareas.find(fase => fase.estado === 'fallida' || fase.estado === 'fallida_auditoria'));
  const verificadas = $derived(tarea?.tareas.filter(fase => fase.estado === 'verificada').length ?? 0);
  const nombres: Record<string, string> = { chat: 'Chat', fases: 'Fases', diff: 'Cambios', diseno: 'Diseño' };
  const ordenPestanas = $derived(idTarea ? pestanasProyecto.map(p => p.id) : ['lienzo', 'codigo']);
  let contenidoPestana = $state<HTMLElement>();
  let cambioPestana = 0;
  let panelListo = $state<string>();
  $effect(() => {
    const id = portadaTarea ? 'portada' : nav.pestana;
    return despuesDePintar(() => { panelListo = id; });
  });
  function cambiar(id: typeof nav.pestana, evento?: MouseEvent) {
    portadaTarea = false;
    const direccion = sentidoPestana(ordenPestanas, nav.pestana, id);
    const revision = ++cambioPestana;
    irPestana(id);
    if (nav.tarea && ['chat','fases','diff','diseno'].includes(id)) recordarPestana(nav.tarea, id as 'chat' | 'fases' | 'diff' | 'diseno');
    if (!evento?.detail && contenidoPestana) cancelar(contenidoPestana);
    else if (direccion) void tick().then(() => {
      if (revision !== cambioPestana || !contenidoPestana?.isConnected || nav.tarea !== idTarea || nav.pestana !== id) return;
      if (movimientoReducido()) desde(contenidoPestana, { opacidad: 0 }, { dur: fundidoReducido, fundirReducido: true });
      else desde(contenidoPestana, { x: direccion * 8, opacidad: 0 }, { dur: duraciones.control });
    });
  }
  function volver(evento: MouseEvent) {
    const lista = regresarAlOrigen(origen, evento);
    if (idTarea && !lista) irProyecto(idProyecto);
    else irSeccion(origen?.seccion ?? 'proyectos');
  }
  function teclas(e: KeyboardEvent) {
    if (!visible() || e.defaultPrevented || !tarea || !(e.metaKey || e.ctrlKey) || e.shiftKey || e.altKey) return;
    const i = Number(e.key) - 1;
    if (i >= 0 && i < pestanasProyecto.length) { e.preventDefault(); cambiar(pestanasProyecto[i].id); }
  }
</script>

<svelte:window onkeydown={teclas} />

{#if proyecto}
  <section class="proyecto-pagina vista-escritorio">
    <header class="barra-vista-app" class:barra-tarea={tarea} class:barra-proyecto={!tarea}>
      {#if tarea}<button class="control-vista icono-vista" onclick={volver} aria-label={origen?.lista ? 'Volver a la lista' : 'Ver el tablero del proyecto'} title={origen?.lista ? 'Volver a la lista' : proyecto.nombre}><Icono nombre="atras" /></button>
      {:else}<button class="control-vista icono-vista" onclick={volver} aria-label={origen?.seccion === 'lienzo' ? 'Volver al lienzo' : 'Volver a proyectos'} title={origen?.seccion === 'lienzo' ? 'Lienzo' : 'Proyectos'}><Icono nombre="atras" /></button>{/if}
      {#if tarea}
        <div class="identidad-tarea" data-momento-cabecera>
          <h2 class="titulo-vista-app" title={tarea.titulo}><span data-texto-titulo>{tarea.titulo}</span></h2>
          <span class="subtitulo" data-subtitulo title={proyecto.nombre}>{proyecto.nombre}{tarea.tareas.length ? ` · Fase ${numeroCR.format(numeroFase(tarea, decision))} de ${numeroCR.format(tarea.tareas.length)}` : ''}</span>
        </div>
      {:else}
        <div class="identidad-tarea">
          <h2 class="titulo-vista-app">{proyecto.nombre}</h2>
          <span class="subtitulo" data-subtitulo>{#if git?.rama}{git.rama} · {:else if proyecto.base_commit}Base {proyecto.base_commit} · {/if}{numeroCR.format(cantidadTareas)} {cantidadTareas === 1 ? 'tarea' : 'tareas'}</span>
        </div>
      {/if}
      <button class="control-vista icono-vista terminal-vista" aria-label="Abrir terminal" title="Abrir terminal" disabled={!contextoReal?.repo} onclick={terminal}><Icono nombre="portatil" /></button>
      {#if !tarea}
        {#if git?.cambios}<button class="control-vista" title={`${numeroCR.format(git.adelante)} por subir · ${numeroCR.format(git.atras)} por bajar`} onclick={verCambios}>{numeroCR.format(git.cambios)} {git.cambios === 1 ? 'cambio' : 'cambios'} sin guardar</button>{/if}
        <MenuProyecto id={proyecto.id} nombre={proyecto.nombre} />
        <button class="control-vista primaria-vista" use:relleno title="Nueva tarea (⌘N)" onclick={() => nuevaTarea()}><EtiquetaRodante><Icono nombre="mas" />Nueva tarea</EtiquetaRodante></button>
      {/if}
      {#if tarea}
        <details class="popover-vista menu-tarea" use:plegable={{ popover: true, efecto: menu }}>
          <summary class="control-vista icono-vista" aria-label="Opciones de la tarea" title="Opciones de la tarea"><Icono nombre="ordenar" /></summary>
          <div class="contenido-popover-vista">
            {#each Object.entries(herramientasTarea) as [id, nombre] (id)}
              <button type="button" class="control-vista" data-cierra-popover onclick={(evento) => abrirHerramienta(id as HerramientaTarea, evento)}>{nombre}</button>
            {/each}
          </div>
        </details>
      {/if}
    </header>
    <PestanasSeccion etiqueta={tarea ? 'Vistas de la tarea' : 'Vistas del proyecto'}
      activa={tarea ? portadaTarea && nav.pestana === 'chat' ? 'portada' : nav.pestana : nav.pestana === 'codigo' ? 'codigo' : 'portada'}
      seleccionar={(id, e) => {
        if (id === 'portada' && tarea) { cambiar('chat'); portadaTarea = true; }
        else if (id === 'portada') cambiar('lienzo', e);
        else { if (!tarea && id === 'codigo') modoCodigo = 'archivos'; cambiar(id as typeof nav.pestana, e); }
      }}
      secciones={[{ filas: [{ id: 'portada', titulo: 'Portada', icono: 'panel' }] }, {
        titulo: tarea ? 'Tarea' : 'Proyecto',
        filas: tarea ? pestanasProyecto.map(p => ({ id: p.id, titulo: nombres[p.id] ?? p.titulo, icono: iconosPestana[p.id] }))
          : [{ id: 'codigo', titulo: 'Código', icono: 'codigo' }],
      }]}>
    {#if tarea && portadaTarea && nav.pestana === 'chat'}
      <PortadaApp titulo="Portada de la tarea" subtitulo={proyecto.nombre} icono="maletin" conEntrada={false}
        vacio="Esta tarea no tiene fases registradas"
        aviso={faseAuditoria ? undefined : faseConError ? { titulo: faseConError.estado === 'fallida_auditoria' ? 'Fallida por auditoría' : 'Una fase registró un error', detalle: faseConError.motivo || faseConError.criterio, error: true,
          accion: 'Ver fase', abrir: e => { cambiar('fases', e); nav.fase = faseConError.id; } }
          : decision ? { titulo: 'La tarea necesita una revisión', accion: 'Revisar fase', abrir: e => { cambiar('fases', e); nav.fase = decision.id; } } : undefined}
        metricas={tarea.tareas.length ? [
          { etiqueta: 'Fases', valor: tarea.tareas.length }, { etiqueta: 'Verificadas', valor: verificadas, progreso: verificadas / tarea.tareas.length },
        ] : []}
        tituloFilas="Fases" filas={tarea.tareas.slice(0, 6).map((fase, i) => ({
          id: fase.id, titulo: fase.plan_fase?.titulo || fase.criterio || `Fase ${i + 1}`,
          detalle: fase.plan_fase ? AREAS_FASE[fase.plan_fase.area] : undefined,
          abrir: e => { cambiar('fases', e); nav.fase = fase.id; },
        }))}>
        {#if faseAuditoria}<ReauditarFase objetivo={tarea.id} fase={faseAuditoria} />{/if}
        {#if tarea.tareas.some(f => f.mision || f.historial_misiones?.length)}
          <section aria-label="Evidencia de las fases">
            {#each tarea.tareas as fase (fase.id)}<EvidenciaPortadaFase {fase} proyecto={proyecto.id} />{/each}
          </section>
        {/if}
        <AvisoHuellaTarea fases={tarea.tareas} abrir={(fase, e) => { cambiar('fases', e); nav.fase = fase; }} />
      </PortadaApp>
    {:else}
    {#if tarea && nav.pestana !== 'fases'}<TarjetaAprobacion objetivo={tarea} {decision} alVerCambios={(evento) => cambiar('diff', evento)}
      alRevisar={(fase, evento) => { cambiar('fases', evento); nav.fase = fase; }} />{/if}
    {#if errorTerminal}<EstadoVacio tipo="error" titulo="No se pudo abrir la terminal" detalle={errorTerminal} />{/if}
    {#if tarea}<div hidden={nav.pestana !== 'chat' && nav.pestana !== 'fases'}><CorridaDetenida objetivo={tarea} /></div>{/if}
    <div class="cuerpo-proyecto" data-momento-contenido>
    <div bind:this={contenidoPestana} class="vista desplazable-vista" class:codigo={nav.pestana === 'codigo'} class:area-tarea={tarea && (nav.pestana === 'chat' || nav.pestana === 'diff')}>
    {#if panelListo !== nav.pestana}<EstadoVacio tipo="cargando" titulo="Abriendo pestaña…" />
    {:else if nav.pestana === 'codigo'}{#key proyecto.id}{#await import('../inspector/Inspector.svelte')}<EstadoVacio tipo="cargando" titulo="Abriendo código…" />{:then modulo}<modulo.default repo={contextoReal?.repo ?? ''} modoInicial={modoCodigo} />{:catch}<EstadoVacio tipo="error" titulo="No se pudo abrir el inspector." />{/await}{/key}
    {:else if !tarea}{#key proyecto.id}<TableroProyecto {proyecto} repo={contextoReal?.repo ?? ''} {nuevaTarea}
      {avances} />{/key}
    {:else if nav.pestana === 'chat'}<div class="contenido-pestana"><ChatTarea comentariosPasados={comentariosPasados?.tarea === tarea.id ? comentariosPasados?.marca : undefined} /></div>
    {:else if nav.pestana === 'fases'}<div class="contenido-pestana"><PreparacionProyecto repo={contextoReal?.repo ?? ''} /><div class="tarea-fases">{#await import('../persistente/TrabajoPersistente.svelte')}<EstadoVacio tipo="cargando" titulo="Abriendo fases…" />{:then modulo}
      <modulo.default trabajoId={proyecto.trabajo_id} trabajoTitulo={proyecto.nombre} objetivoId={tarea.id} inicial={tarea}
        contexto={contextoReal} seguirNavegacion decisionCompartida={decision?.id} />
    {:catch}<EstadoVacio tipo="error" titulo="No se pudieron abrir las fases." />{/await}</div></div>
    {:else if nav.pestana === 'diff'}<div class="contenido-pestana">{#key tarea.id}{#await import('./DiffTarea.svelte')}<EstadoVacio tipo="cargando" titulo="Abriendo cambios…" />{:then modulo}
      <modulo.default objetivo={tarea} alPasarComentarios={() => { comentariosPasados = { tarea: tarea.id, marca: marcarConfirmacion() }; }} />
    {:catch}<EstadoVacio tipo="error" titulo="No se pudieron abrir los cambios." />{/await}{/key}</div>
    {:else}<div class="contenido-pestana">{#await import('../design/DesignMode.svelte')}<p role="status">Abriendo diseño…</p>{:then modulo}<modulo.default />{:catch}<p role="alert">No se pudo abrir Diseño.</p>{/await}</div>{/if}
    </div>
    </div>
    {/if}
    </PestanasSeccion>
  </section>
  {#if tarea && herramienta}
    <dialog class="dialogo-herramienta vista-escritorio" aria-labelledby={tituloHerramienta} use:modalNativo
      transition:alternarMovimiento|global={{ ...borde, vars: { y: 32, opacidad: 0 }, habilitado: () => herramientaConPuntero }}
      oncancel={(evento) => { evento.preventDefault(); cerrarHerramienta(); }}>
      <header class="barra-vista-app">
        <h2 class="titulo-vista-app" id={tituloHerramienta}>{herramientasTarea[herramienta]}</h2>
        <span class="relleno-vista"></span>
        <button class="control-vista icono-vista" aria-label="Cerrar" onclick={(evento) => cerrarHerramienta(evento.detail > 0)}><Icono nombre="cerrar" /></button>
      </header>
      <div class="contenido-herramienta">
        {#await import('../persistente/TrabajoPersistente.svelte')}
          <EstadoVacio tipo="cargando" titulo="Abriendo opciones…" />
        {:then modulo}
          <modulo.default trabajoId={proyecto.trabajo_id} objetivoId={tarea.id} inicial={tarea}
            contexto={contextoReal} seguirNavegacion {herramienta} />
        {:catch}
          <EstadoVacio tipo="error" titulo="No se pudieron abrir las opciones." />
        {/await}
      </div>
    </dialog>
  {/if}
  {#if criterioNueva !== null}
    <NuevaTarea abierto proyectoInicial={proyecto.id} criterioInicial={criterioNueva} alCerrar={() => (criterioNueva = null)} />
  {/if}
{:else}
  <EstadoVacio icono="maletin" titulo="Este proyecto ya no está disponible" detalle="Puede que se haya eliminado o que todavía no termine de cargar."><button class="b" onclick={() => irSeccion('proyectos')}>Volver a proyectos</button></EstadoVacio>
{/if}

<style>
  .proyecto-pagina:global([inert]) { position:relative; z-index:1; }
  .proyecto-pagina { display:flex; flex-direction:column; height:100%; container:proyecto / inline-size; }
  .barra-tarea { position:relative; z-index:5; min-height:52px; }
  .identidad-tarea { flex:1; min-width:0; }
  .identidad-tarea h2 { overflow:hidden; }
  .identidad-tarea span { display:block; overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  .subtitulo { color:var(--txt2); font-size:var(--f-etiqueta); }
  .menu-tarea .contenido-popover-vista { width:max-content; min-width:11rem; padding:4px; }
  .menu-tarea button { display:flex; width:100%; justify-content:flex-start; }
  .cuerpo-proyecto { display:flex; flex:1; min-height:0; min-width:0; }
  .dialogo-herramienta { width:min(40rem, calc(100vw - 32px)); max-height:80dvh; padding:0; border:1px solid var(--borde-vista); border-radius:var(--r-dialogo); box-shadow:var(--sombra-menu); }
  .dialogo-herramienta::backdrop { background:rgb(0 0 0 / .35); }
  .contenido-herramienta { padding:12px; }
  .vista { display:grid; grid-template-columns:minmax(0,1fr); align-content:start; padding-inline:var(--espacio-vista); padding-block-start:var(--espacio-vista); }
  .vista.codigo { grid-template-rows:minmax(0,1fr); }
  .vista:has(> :global(.tablero)) { padding:0; overflow-x:hidden; }
  .vista.codigo > :global(*) { grid-area:1/1; }
  .contenido-pestana { grid-area:1/1; min-width:0; }
  .tarea-fases :global(.modulo-persistente) { padding:0; min-height:0; overflow-wrap:anywhere; }
  .tarea-fases :global(.panel-contenido) { display:block; }
  .vista.area-tarea { grid-template-rows:minmax(0,1fr); padding:0; overflow:hidden; }
  .area-tarea .contenido-pestana { min-height:0; }
  @container proyecto (max-width:680px) {
    .barra-vista-app { flex-wrap:wrap; padding-block:6px; }
  }
  @container proyecto (max-width:520px) {
    .barra-proyecto .identidad-tarea { flex-basis:calc(100% - 46px); }
  }
</style>
