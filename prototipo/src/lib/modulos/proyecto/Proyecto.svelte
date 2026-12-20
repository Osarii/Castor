<script lang="ts">
  import EvidenciaPortadaFase from '$lib/modulos/persistente/EvidenciaPortadaFase.svelte';
  import { AREAS_FASE } from '$lib/modulos/persistente/planFasesModelo';
  import ReauditarFase from '$lib/modulos/persistente/ReauditarFase.svelte';
  import { faseConAuditoriaIncompleta } from '$lib/modulos/persistente/auditoriaModelo';
  import { regresarAlOrigen, tomarOrigenVista } from './movimientoProyecto';
  import { ultimoIntegrado } from './cierre/recorridoModelo';
  import { despuesDePintar } from '$lib/ui/movimiento/cuadro';
  import { alternarMovimiento, borde, menu, relleno, scrollSuave } from '$lib/ui/movimiento';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import LimiteVista from '$lib/shell/LimiteVista.svelte';
  import { modalNativo, plegable } from '$lib/ui/transicion';
  import { interfaz } from '$lib/shell/escritorio.svelte';
  import { usarNavegacion } from '$lib/estado/navegacion.svelte';
  const { nav, irPestana, irProyecto, irTarea, irSeccion } = usarNavegacion();

  import { buscarProyecto, chats, tareasUI, tareasVisibles, marcarVista, recordarPestana } from '$lib/estado';
  import Icono from '$lib/ui/Icono.svelte';
  import { marcarConfirmacion, type MarcaConfirmacion } from '$lib/ui/Confirmacion.svelte';
  import PestanasSeccion from '$lib/ui/PestanasSeccion.svelte';
  import PortadaApp from '$lib/ui/PortadaApp.svelte';
  import AvisoHuellaTarea from './AvisoHuellaTarea.svelte';
  import type { NombreIcono } from '$lib/iconos';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import { pestanasProyecto } from '$lib/modulos/registro';
  import { getContext, untrack } from 'svelte';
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
  function nuevaTarea(criterio = '') { criterioNueva = criterio; }
  function verCambios() { cambiar('diff'); }
  import ChatTarea from '../chat/ChatTarea.svelte';
  import CorridaDetenida from '../persistente/CorridaDetenida.svelte';
  import PreparacionProyecto from './PreparacionProyecto.svelte';
  import ReanudarProyecto from '../persistente/ReanudarProyecto.svelte';
  import ReintentarFase from '../persistente/ReintentarFase.svelte';
  import AjusteProximoIntento from '../persistente/AjusteProximoIntento.svelte';
  import { fasePausadaAjustable } from '../persistente/presentacionFaseModelo';
  import { ejecucionAutomatica } from '../persistente/modelo';
  import TarjetaAprobacion from '$lib/shell/TarjetaAprobacion.svelte';
  import { decisionTarea, herramientasTarea, numeroFase, type HerramientaTarea } from './tareaInterior';
  import { causaNoCompletada } from '../persistente/clasificadorFalloModelo';

  const idProyecto = untrack(() => nav.proyecto ?? '');
  const idTarea = untrack(() => nav.tarea);
  const proyecto = $derived(buscarProyecto(idProyecto));
  const importacion = $derived(chats.contextos[idProyecto]?.importacion);
  const verInforme = $derived(!!importacion && !idTarea && nav.pestana === 'lienzo' &&
    (interfaz.informeImportacion?.id === idProyecto ? interfaz.informeImportacion.visible : importacion.estado !== 'aceptado'));
  function alternarInforme() {
    interfaz.informeImportacion = { id: idProyecto, visible: !verInforme };
    if (nav.pestana !== 'lienzo') irPestana('lienzo');
  }
  const { origen } = untrack(() => tomarOrigenVista(nav, idTarea ?? idProyecto, !!idTarea));
  const contextoReal = $derived.by(() => { if (!proyecto) return null; const c = chats.contextos[proyecto.id]; return { repo: proyecto.repo || c?.repo || "", base_commit: proyecto.base_commit || c?.base_commit || "", archivos: c?.archivos_codigo ?? [], pruebas: c?.archivos_pruebas ?? [], test_command: c?.test_command || "" }; });
  const git = $derived(gitProyecto[idProyecto]);
  const repoGit = $derived(contextoReal?.repo);
  const tareasProyecto = $derived(tareasVisibles().filter(t => t.proyecto.id === idProyecto));
  const cantidadTareas = $derived(tareasProyecto.length);
  const terminada = $derived(ultimoIntegrado(tareasProyecto));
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
  const faseReintento = $derived(decision?.reintento.length ? tarea?.tareas.find(f => f.id === decision?.id) : undefined);

  $effect(() => { if (visible() && nav.tarea && tarea) marcarVista(nav.tarea); });
  const iconosPestana: Record<string, NombreIcono> = { tablero: 'ventanas', chat: 'chat', fases: 'onda', diff: 'notas', diseno: 'mosaico', codigo: 'codigo' };
  let portadaTarea = $state(untrack(() => !!idTarea && nav.pestana === 'chat'));
  const faseAuditoria = $derived(tarea && !tarea.cancelado ? faseConAuditoriaIncompleta(tarea.tareas) : undefined);
  const faseConError = $derived(tarea?.tareas.find(fase => fase.estado === 'fallida' || fase.estado === 'fallida_auditoria'));
  const verificadas = $derived(tarea?.tareas.filter(fase => fase.estado === 'verificada').length ?? 0);
  const nombres: Record<string, string> = { chat: 'Chat', fases: 'Fases', diff: 'Cambios', diseno: 'Diseño' };
  function cambiar(id: typeof nav.pestana) {
    portadaTarea = false;
    irPestana(id);
    if (nav.tarea && ['chat','fases','diff','diseno'].includes(id)) recordarPestana(nav.tarea, id as 'chat' | 'fases' | 'diff' | 'diseno');
  }
  function volver(evento: MouseEvent) {
    const lista = regresarAlOrigen(origen, evento);
    if (idTarea && !lista) irProyecto(idProyecto);
    else irSeccion(origen?.seccion ?? 'proyectos');
  }
</script>

{#snippet revisionTarea()}
  {#if tarea}
    <LimiteVista mensaje="No se pudieron abrir los cambios.">
    {#await import('./DiffTarea.svelte')}<CargaEscritorio mensaje="Cargando cambios…" />{:then modulo}
      <modulo.default objetivo={tarea} repo={contextoReal?.repo ?? ''} faseInicial={nav.faseCodigo}
        alPasarComentarios={() => { comentariosPasados = { tarea: tarea.id, marca: marcarConfirmacion() }; }} />
    {/await}
    </LimiteVista>
  {/if}
{/snippet}

{#if proyecto}
  <section class="proyecto-pagina vista-escritorio">
    <header class="barra-vista-app" class:barra-tarea={tarea} class:barra-proyecto={!tarea}>
      {#if tarea}<button class="control-vista icono-vista" onclick={volver} aria-label={origen?.lista ? 'Volver a la lista' : 'Volver al proyecto'} title={origen?.lista ? 'Volver a la lista' : proyecto.nombre}><Icono nombre="atras" /></button>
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
        {#if importacion}<button class="control-vista" aria-pressed={verInforme} onclick={alternarInforme}>{verInforme ? 'Ver tareas' : 'Ver informe'}</button>{/if}
        {#if !verInforme}<button class="control-vista primaria-vista" use:relleno title="Nueva tarea (⌘N)" onclick={() => nuevaTarea()}><EtiquetaRodante><Icono nombre="mas" />Nueva tarea</EtiquetaRodante></button>{/if}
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
      activa={tarea ? portadaTarea && nav.pestana === 'chat' ? 'portada' : nav.pestana : ['tablero', 'chat', 'fases', 'diseno', 'codigo'].includes(nav.pestana) ? nav.pestana : 'portada'}
      seleccionar={id => {
        if (id === 'portada' && tarea) { cambiar('chat'); portadaTarea = true; }
        else if (id === 'portada') cambiar('lienzo');
        else cambiar(id as typeof nav.pestana);
      }}
      secciones={[{ filas: [{ id: 'portada', titulo: 'Portada', icono: 'panel' }] }, {
        titulo: tarea ? 'Tarea' : 'Proyecto',
        filas: pestanasProyecto.map(p => ({ id: p.id, titulo: nombres[p.id] ?? p.titulo, icono: iconosPestana[p.id] })),
      }]}>
    {#if tarea && portadaTarea && nav.pestana === 'chat'}
      {@const pausado = tarea.pausado && !tarea.cancelado && !tarea.vencido}
      {@const fasePausada = tarea.tareas.find(fase => fasePausadaAjustable(tarea, fase))}
      {#snippet reanudarPortada()}
        {#if faseReintento && decision}
          {#key faseReintento.id}<ReintentarFase objetivo={tarea} fase={faseReintento} botones={decision.reintento} />{/key}
        {:else}
          {#key tarea.id}<ReanudarProyecto objetivo={tarea} />{/key}
          {#if fasePausada}
            {#key fasePausada.id}<AjusteProximoIntento objetivo={tarea.id} fase={fasePausada.id} />{/key}
          {/if}
        {/if}
      {/snippet}
      <PortadaApp titulo="Portada de la tarea" subtitulo={proyecto.nombre} icono="maletin" conEntrada={false}
        vacio="Esta tarea no tiene fases registradas"
        accionAviso={faseReintento || pausado ? reanudarPortada : undefined}
        aviso={faseReintento && decision ? { titulo: `La fase ${decision.numero} requiere atención`, detalle: decision.porQue || decision.motivo, error: true }
          : pausado ? { titulo: 'Proyecto en pausa' } : faseAuditoria ? undefined : faseConError ? { titulo: faseConError.estado === 'fallida_auditoria' ? 'Fallida por auditoría' : 'Una fase registró un error', detalle: causaNoCompletada(faseConError) || faseConError.motivo || faseConError.criterio, error: true,
          accion: 'Ver fase', abrir: () => { cambiar('fases'); nav.fase = faseConError.id; } }
          : decision ? { titulo: 'La tarea necesita una revisión', detalle: decision.porQue, accion: 'Revisar fase', abrir: () => { cambiar('fases'); nav.fase = decision.id; } } : undefined}
        metricas={tarea.tareas.length ? [
          { etiqueta: 'Fases', valor: tarea.tareas.length }, { etiqueta: 'Verificadas', valor: verificadas, progreso: verificadas / tarea.tareas.length },
        ] : []}
        tituloFilas="Fases" filas={tarea.tareas.slice(0, 6).map((fase, i) => ({
          id: fase.id, titulo: fase.plan_fase?.titulo || fase.criterio || `Fase ${i + 1}`,
          detalle: fase.plan_fase ? AREAS_FASE[fase.plan_fase.area] : undefined,
          abrir: () => { cambiar('fases'); nav.fase = fase.id; },
        }))}>
        {#if faseAuditoria}<ReauditarFase objetivo={tarea.id} fase={faseAuditoria} />{/if}
        {#if tarea.tareas.some(f => f.mision || f.historial_misiones?.length)}
          <section aria-label="Evidencia de las fases">
            {#each tarea.tareas as fase (fase.id)}<EvidenciaPortadaFase {fase} proyecto={proyecto.id} />{/each}
          </section>
        {/if}
        <AvisoHuellaTarea fases={tarea.tareas} abrir={fase => { cambiar('fases'); nav.fase = fase; }} />
      </PortadaApp>
    {:else}
    {#if tarea && nav.pestana === 'chat'}<TarjetaAprobacion objetivo={tarea} {decision} alVerCambios={() => cambiar('diff')}
      alRevisar={fase => { cambiar('fases'); nav.fase = fase; }} />{/if}
    {#if errorTerminal}<EstadoVacio tipo="error" titulo="No se pudo abrir la terminal" detalle={errorTerminal} />{/if}
    {#if tarea}<div hidden={nav.pestana !== 'chat' && nav.pestana !== 'fases'}><CorridaDetenida objetivo={tarea} /></div>{/if}
    <div class="cuerpo-proyecto" data-momento-contenido>
    <div class="vista desplazable-vista" class:codigo={nav.pestana === 'codigo'} class:area-tarea={tarea && nav.pestana === 'chat'} use:scrollSuave={{ delegar: true }}>
    {#if nav.pestana === 'codigo'}
      <LimiteVista mensaje="No se pudo abrir Código.">
      {#await import('../inspector/Inspector.svelte')}<CargaEscritorio mensaje="Cargando código…" />{:then modulo}
        <modulo.default repo={contextoReal?.repo ?? ''} modoInicial={nav.modoCodigo} alCambiar={modo => nav.modoCodigo = modo} revisionTarea={tarea ? revisionTarea : undefined} />
      {/await}
      </LimiteVista>
    {:else if nav.pestana === 'diseno'}
      <div class="contenido-pestana">
        <LimiteVista mensaje="No se pudo abrir Diseño.">
          {#await import('../design/DesignMode.svelte')}<CargaEscritorio mensaje="Cargando diseño…" />{:then modulo}<modulo.default />{/await}
        </LimiteVista>
      </div>
    {:else if nav.pestana === 'tablero'}
      {#key proyecto.id}<TableroProyecto vista="tablero" {proyecto} repo={contextoReal?.repo ?? ''} {nuevaTarea} {avances} />{/key}
    {:else if !tarea}
      {#if verInforme && importacion}
        <LimiteVista mensaje="No se pudo abrir el informe de importación.">
          {#await import('$lib/modulos/importacion/InformeImportacion.svelte') then modulo}
            <modulo.default {proyecto} {importacion} />
          {/await}
        </LimiteVista>
      {:else if nav.pestana === 'fases'}
        {#if tareasUI.error}<EstadoVacio tipo="error" titulo="No se pudieron cargar las tareas" detalle={tareasUI.error} />
        {:else if !tareasUI.cargado}<CargaEscritorio mensaje="Cargando fases…" />
        {:else}<EstadoVacio icono="onda" titulo="Este proyecto todavía no tiene tareas" />{/if}
      {:else if nav.pestana === 'chat'}
        {@const destino = nav.pestana}
        <div class="elegir-tarea" aria-label="Tareas del proyecto">
          {#each tareasVisibles().filter(t => t.proyecto.id === proyecto.id) as fila (fila.id)}
            <button class="fila-escritorio" onclick={() => irTarea(proyecto.id, fila.id, destino)}><Icono nombre={destino === 'chat' ? 'chat' : 'onda'} />{fila.titulo}</button>
          {:else}<p>Este proyecto todavía no tiene tareas.</p>{/each}
        </div>
      {:else}
        {#if terminada}
          {#key terminada.id}
            {#await import('./cierre/ResumenCierre.svelte') then modulo}
              <modulo.default id={terminada.id} proyectoId={proyecto.id} abrirRecorrido={nav.recorrido === proyecto.id}
                alAbrirRecorrido={() => nav.recorrido = null} />
            {/await}
          {/key}
        {/if}
        {#key proyecto.id}<TableroProyecto {proyecto} repo={contextoReal?.repo ?? ''} {nuevaTarea} {avances} />{/key}
      {/if}
    {:else if nav.pestana === 'chat'}<div class="contenido-pestana"><ChatTarea comentariosPasados={comentariosPasados?.tarea === tarea.id ? comentariosPasados?.marca : undefined} /></div>
    {:else if nav.pestana === 'fases'}<div class="contenido-pestana">
      {#if !ejecucionAutomatica(tarea)}<PreparacionProyecto repo={contextoReal?.repo ?? ''} />{/if}
      <div class="tarea-fases">
      <LimiteVista mensaje="No se pudieron abrir las fases.">
      {#await import('../persistente/TrabajoPersistente.svelte')}<CargaEscritorio mensaje="Cargando fases…" />{:then modulo}
      <modulo.default trabajoId={proyecto.trabajo_id} trabajoTitulo={proyecto.nombre} objetivoId={tarea.id} inicial={tarea}
        contexto={contextoReal} seguirNavegacion decisionCompartida={decision?.id} />
      {/await}
      </LimiteVista></div></div>
    {/if}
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
  .dialogo-herramienta::backdrop { background:var(--velo-herramienta); }
  .contenido-herramienta { padding:12px; }
  .vista { display:grid; grid-template-columns:minmax(0,1fr); align-content:start; padding-inline:var(--espacio-vista); padding-block-start:var(--espacio-vista); }
  .vista.codigo { grid-template-rows:minmax(0,1fr); }
  .vista:has(> :global(.tablero)) { padding:0; overflow-x:hidden; }
  .vista.codigo > :global(*) { grid-area:1/1; }
  .elegir-tarea { min-width:0; font-size:13px; color:var(--txt2); }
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
