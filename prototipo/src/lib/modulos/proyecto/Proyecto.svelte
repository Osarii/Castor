<script lang="ts">
  import { abrirDesdeFila, regresarAlOrigen, tomarOrigenVista } from './movimientoProyecto';
  import { despuesDePintar } from '$lib/ui/movimiento/cuadro';
  import { alternarMovimiento, borde, scrollSuave } from '$lib/ui/movimiento';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import LimiteVista from '$lib/shell/LimiteVista.svelte';
  import { modalNativo } from '$lib/ui/transicion';
  import { interfaz } from '$lib/shell/escritorio.svelte';
  import { usarNavegacion } from '$lib/estado/navegacion.svelte';
  const { nav, irPestana, irProyecto, irTarea, irSeccion } = usarNavegacion();

  import { buscarProyecto, chats, tareasUI, tareasVisibles, abrirPestanaTarea, marcarVista, recordarPestana } from '$lib/estado';
  import Icono from '$lib/ui/Icono.svelte';
  import { marcarConfirmacion, type MarcaConfirmacion } from '$lib/ui/Confirmacion.svelte';
  import PestanasSeccion from '$lib/ui/PestanasSeccion.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import { pestanasProyecto } from '$lib/modulos/registro';
  import { getContext, untrack } from 'svelte';
  import type { PestanaTarea } from '$lib/estado/tareasModelo';
  import { abrirTerminalHumana } from '$lib/modulos/terminal/servicio';
  let errorTerminal = $state('');
  async function terminal(e: Event) {
    try { await abrirTerminalHumana(e, { repo: contextoReal?.repo }); errorTerminal = ''; }
    catch (e) { errorTerminal = String(e); }
  }
  let herramienta = $state<HerramientaTarea | null>(null);
  let herramientaConPuntero = false;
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
  import PortadaProyecto from './PortadaProyecto.svelte';
  import { abrirEvidenciaPortada } from './navegacionPortada';
  import CabeceraProyecto from './CabeceraProyecto.svelte';
  import { ayudaCambios, ayudaProyecto, pedirChat, tomarChatPedido } from './cabeceraProyectoModelo';
  import { resolverTareaFases } from '$lib/estado/fasesProyectoModelo';
  import './proyecto.css';
  import { gitProyecto } from '$lib/estado/gitProyecto.svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { enTauri } from '$lib/util/tauri';
  import NuevaTarea from '$lib/layout/NuevaTarea.svelte';
  let criterioNueva = $state<string | null>(null);
  function nuevaTarea(criterio = '') { criterioNueva = criterio; }
  import ChatTarea from '../chat/ChatTarea.svelte';
  import CorridaDetenida from '../persistente/CorridaDetenida.svelte';
  import PreparacionProyecto from './PreparacionProyecto.svelte';
  import { ejecucionAutomatica } from '../persistente/modelo';
  import TarjetaAprobacion from '$lib/shell/TarjetaAprobacion.svelte';
  import { decisionTarea, herramientasTarea, type HerramientaTarea } from './tareaInterior';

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
  // La tarea elegida; si se ve el proyecto entero, la que trabaja, la que te necesita o la más reciente.
  const idPrincipal = $derived(idTarea ?? resolverTareaFases(tareasProyecto, idProyecto));
  const principal = $derived(tareasProyecto.find(t => t.id === idPrincipal));
  $effect(() => {
    const repo = repoGit;
    if (!repo || !enTauri()) return;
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
  let portadaTarea = $state(untrack(() => !tomarChatPedido(idTarea) && !!idTarea && nav.pestana === 'chat'));
  const enPortada = $derived(idTarea ? portadaTarea && nav.pestana === 'chat' : !['tablero', 'chat', 'fases', 'diseno', 'codigo'].includes(nav.pestana));
  const nombres: Record<string, string> = { chat: 'Chat', diseno: 'Diseño' };
  function cambiar(id: typeof nav.pestana) {
    portadaTarea = false;
    irPestana(id);
    if (nav.tarea && ['chat','fases','diff','diseno'].includes(id)) recordarPestana(nav.tarea, id as 'chat' | 'fases' | 'diff' | 'diseno');
  }
  function seleccionar(id: string) {
    if (id === 'portada') {
      cambiar(idTarea ? 'chat' : 'lienzo');
      portadaTarea = !!idTarea;
    } else if (id === 'chat' && !idTarea && idPrincipal) {
      pedirChat(idPrincipal);
      irTarea(idProyecto, idPrincipal, 'chat');
    } else cambiar(id === 'codigo' && !idTarea && git?.cambios ? 'diff' : id as typeof nav.pestana);
  }
  /** Cambia de tarea sin salir de la pestaña. */
  function elegirTarea(id: string) {
    const pestana = nav.pestana === 'codigo' && nav.modoCodigo === 'cambios' ? 'diff' : nav.pestana;
    if (!id) return irProyecto(idProyecto, ['codigo', 'diseno'].includes(nav.pestana) ? pestana : 'lienzo');
    if (nav.pestana === 'chat' && !enPortada) pedirChat(id);
    irTarea(idProyecto, id, enPortada ? 'chat' : pestana);
  }
  /** Abre una tarea, o una de sus fases, desde la Portada o el Tablero. */
  function abrirTarea(id: string, pestana: PestanaTarea, fase?: string, evidencia = false) {
    abrirPestanaTarea(id);
    if (id === idTarea) cambiar(pestana);
    else {
      abrirDesdeFila(nav, id);
      if (pestana === 'chat') pedirChat(id);
      irTarea(idProyecto, id, pestana);
    }
    nav.fase = fase ?? null;
    if (fase && evidencia) abrirEvidenciaPortada(nav, id, fase);
  }
  const etiquetaVolver = $derived(idTarea ? origen?.lista ? 'Volver a la lista' : 'Volver al proyecto'
    : origen?.seccion === 'lienzo' ? 'Volver al lienzo' : 'Volver a proyectos');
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
  <section class="proyecto-pagina vista-escritorio estilo-proyecto">
    <CabeceraProyecto id={proyecto.id} nombre={proyecto.nombre} ayuda={ayudaProyecto(git, proyecto.base_commit)} volver={etiquetaVolver} alVolver={volver}
      tareas={tareasProyecto} elegida={idTarea} {principal} conTodas={enPortada || !['chat', 'fases'].includes(nav.pestana)} conSenal={!enPortada} alElegir={elegirTarea}
      terminal={!!contextoReal?.repo} alTerminal={terminal} informe={verInforme} alInforme={importacion && !tarea ? alternarInforme : undefined}
      alHerramienta={tarea ? abrirHerramienta : undefined} alNueva={verInforme ? undefined : () => nuevaTarea()} />
    <PestanasSeccion etiqueta={tarea ? 'Vistas de la tarea' : 'Vistas del proyecto'} activa={enPortada ? 'portada' : nav.pestana} {seleccionar}
      secciones={[{ filas: [{ id: 'portada', titulo: 'Portada' }, ...pestanasProyecto.map(p => ({
        id: p.id, titulo: nombres[p.id] ?? p.titulo, ...(p.id === 'codigo' && git?.cambios ? { cantidad: git.cambios, ayuda: ayudaCambios(git) } : {}),
      }))] }]}>
    {#if tarea && nav.pestana === 'chat' && !enPortada}<TarjetaAprobacion objetivo={tarea} {decision} alVerCambios={() => cambiar('diff')}
      alRevisar={fase => { cambiar('fases'); nav.fase = fase; }} />{/if}
    {#if errorTerminal}<EstadoVacio tipo="error" titulo="No se pudo abrir la terminal" detalle={errorTerminal} />{/if}
    {#if tarea}<div hidden={enPortada || nav.pestana !== 'chat' && nav.pestana !== 'fases'}><CorridaDetenida objetivo={tarea} /></div>{/if}
    <div class="cuerpo-proyecto" data-momento-contenido>
    <div class="vista desplazable-vista" class:codigo={nav.pestana === 'codigo'} class:area-tarea={tarea && nav.pestana === 'chat' && !enPortada} class:portada={enPortada} class:hoja-fases={!enPortada && nav.pestana === 'fases'} use:scrollSuave={{ delegar: true }}>
    {#if enPortada && !(verInforme && importacion)}
      {#key proyecto.id}<PortadaProyecto {proyecto} tareas={tareasProyecto} enfocada={idPrincipal} repo={contextoReal?.repo ?? ''} {nuevaTarea} elegir={elegirTarea} abrir={abrirTarea} />{/key}
    {:else if nav.pestana === 'codigo'}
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
      {#key proyecto.id}<TableroProyecto proyecto={proyecto.id} tareas={tareasProyecto} {nuevaTarea} abrir={(id, fase) => abrirTarea(id, 'fases', fase)} />{/key}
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
    </PestanasSeccion>
  </section>
  {#if tarea && herramienta}
    <dialog class="dialogo-herramienta vista-escritorio estilo-proyecto" aria-labelledby={tituloHerramienta} use:modalNativo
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
  .cuerpo-proyecto { display:flex; flex:1; min-height:0; min-width:0; }
  .dialogo-herramienta { width:min(40rem, calc(100vw - 32px)); max-height:80dvh; padding:0; border:1px solid var(--borde-vista); border-radius:var(--r-dialogo); box-shadow:var(--sombra-menu); }
  .dialogo-herramienta::backdrop { background:var(--velo-herramienta); }
  .contenido-herramienta { padding:12px; }
  .vista { display:grid; grid-template-columns:minmax(0,1fr); align-content:start; padding-inline:var(--espacio-vista); padding-block-start:var(--espacio-vista); }
  .vista.codigo { grid-template-rows:minmax(0,1fr); }
  .vista.hoja-fases { padding:18px clamp(24px, 4cqi, 64px) 32px 58px; }
  .vista.portada { padding:0; overflow-x:hidden; }
  .vista.codigo > :global(*) { grid-area:1/1; }
  .elegir-tarea { min-width:0; font-size:13px; color:var(--txt2); }
  .contenido-pestana { grid-area:1/1; min-width:0; }
  .tarea-fases :global(.modulo-persistente) { padding:0; min-height:0; overflow-wrap:anywhere; }
  .tarea-fases :global(.panel-contenido) { display:block; }
  .vista.area-tarea { grid-template-rows:minmax(0,1fr); padding:0; overflow:hidden; }
  .area-tarea .contenido-pestana { min-height:0; }
</style>
