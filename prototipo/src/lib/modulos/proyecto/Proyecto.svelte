<script lang="ts">
  import { abrirDesdeFila, regresarAlOrigen, tomarOrigenVista } from './movimientoProyecto';
  import { despuesDePintar } from '$lib/ui/movimiento/cuadro';
  import { alternarMovimiento, borde, relleno, scrollSuave } from '$lib/ui/movimiento';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import LimiteVista from '$lib/shell/LimiteVista.svelte';
  import { modalNativo } from '$lib/ui/transicion';
  import { interfaz } from '$lib/shell/escritorio.svelte';
  import { usarNavegacion } from '$lib/estado/navegacion.svelte';
  const { nav, irPestana, irProyecto, irTarea, irSeccion } = usarNavegacion();

  import { buscarProyecto, chats, guardarContextoLocal, tareasUI, tareasVisibles, abrirPestanaTarea, marcarVista, recordarPestana } from '$lib/estado';
  import Icono from '$lib/ui/Icono.svelte';
  import { marcarConfirmacion, type MarcaConfirmacion } from '$lib/ui/Confirmacion.svelte';
  import PestanasSeccion from '$lib/ui/PestanasSeccion.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import { pestanasProyecto } from '$lib/modulos/registro';
  import { getContext, untrack, type Snippet } from 'svelte';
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
  import FasesProyecto from './FasesProyecto.svelte';
  import VacioProyecto from './VacioProyecto.svelte';
  import PortadaProyecto from './PortadaProyecto.svelte';
  import { abrirEvidenciaPortada } from './navegacionPortada';
  import CabeceraProyecto from './CabeceraProyecto.svelte';
  import { ayudaCambios, ayudaProyecto, pedirChat, tomarChatPedido } from './cabeceraProyectoModelo';
  import { manda, rondas } from '../tablero/tableroModelo';
  import './proyecto.css';
  import { gitProyecto } from '$lib/estado/gitProyecto.svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { enTauri } from '$lib/util/tauri';
  import NuevaTarea from '$lib/layout/NuevaTarea.svelte';
  let criterioNueva = $state<string | null>(null);
  function nuevaTarea(criterio = '') { criterioNueva = criterio; }
  import ChatTarea from '../chat/ChatTarea.svelte';
  import CorridaDetenida from '../persistente/CorridaDetenida.svelte';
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
  const tareasProyecto = $derived(rondas(tareasVisibles().filter(t => t.proyecto.id === idProyecto), idTarea));
  // La elección explícita tiene prioridad al abrir una fase concreta.
  const idPrincipal = $derived(idTarea ?? manda(tareasProyecto)?.id);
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
  const enPortada = $derived(idTarea ? portadaTarea && nav.pestana === 'chat' : !['chat', 'fases', 'diseno', 'codigo'].includes(nav.pestana));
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
    } else if (id === 'fases' && !idTarea && idPrincipal) {
      irTarea(idProyecto, idPrincipal, 'fases');
    } else if (id === 'chat' && !idTarea && idPrincipal) {
      pedirChat(idPrincipal);
      irTarea(idProyecto, idPrincipal, 'chat');
    } else cambiar(id === 'codigo' && !idTarea && git?.cambios ? 'diff' : id as typeof nav.pestana);
  }
  /** Cambia de tarea sin salir de la pestaña. */
  function elegirTarea(id: string) {
    const pestana = nav.pestana === 'codigo' && nav.modoCodigo === 'cambios' ? 'diff' : nav.pestana;
    if (!id && nav.pestana === 'fases') {
      const activa = manda(tareasProyecto);
      if (activa) return irTarea(idProyecto, activa.id, 'fases');
    }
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
  async function elegirCarpeta() {
    const { open } = await import('@tauri-apps/plugin-dialog');
    const id = idProyecto, elegida = await open({ directory: true, multiple: false, title: 'Elegí la carpeta del proyecto' });
    if (typeof elegida !== 'string') return;
    const previo = chats.contextos[id];
    guardarContextoLocal(id, { ...previo, repo: elegida, base_commit: previo?.base_commit ?? '', archivos_codigo: previo?.archivos_codigo ?? [], archivos_pruebas: previo?.archivos_pruebas ?? [] });
  }
</script>

{#snippet revisionTarea(selector: Snippet)}
  {#if tarea}
    <LimiteVista mensaje="No se pudieron abrir los cambios.">
    {#await import('./DiffTarea.svelte')}<CargaEscritorio mensaje="Cargando cambios…" />{:then modulo}
      <modulo.default objetivo={tarea} repo={contextoReal?.repo ?? ''} faseInicial={nav.faseCodigo} {selector}
        alPasarComentarios={() => { comentariosPasados = { tarea: tarea.id, marca: marcarConfirmacion() }; }} />
    {/await}
    </LimiteVista>
  {/if}
{/snippet}

{#if proyecto}
  <section class="proyecto-pagina vista-escritorio estilo-proyecto">
    <CabeceraProyecto id={proyecto.id} nombre={proyecto.nombre} ayuda={ayudaProyecto(git, proyecto.base_commit)} volver={etiquetaVolver} alVolver={volver}
      tareas={tareasProyecto} elegida={idTarea} {principal} conTodas={enPortada || nav.pestana !== 'chat'} conSenal={!enPortada} alElegir={elegirTarea}
      terminal={!!contextoReal?.repo} alTerminal={terminal} informe={verInforme} alInforme={importacion && !tarea ? alternarInforme : undefined}
      alHerramienta={tarea ? abrirHerramienta : undefined} alNueva={verInforme ? undefined : () => nuevaTarea()} />
    <PestanasSeccion etiqueta={tarea ? 'Vistas de la tarea' : 'Vistas del proyecto'} activa={enPortada ? 'portada' : nav.pestana} {seleccionar}
      secciones={[{ filas: [{ id: 'portada', titulo: 'Portada' }, ...pestanasProyecto.map(p => ({
        id: p.id, titulo: nombres[p.id] ?? p.titulo, ...(p.id === 'codigo' && git?.cambios ? { cantidad: git.cambios, ayuda: ayudaCambios(git) } : {}),
      }))] }]}>
    {#if tarea && nav.pestana === 'chat' && !enPortada}<TarjetaAprobacion objetivo={tarea} {decision} alVerCambios={() => cambiar('diff')}
      alRevisar={fase => { cambiar('fases'); nav.fase = fase; }} />{/if}
    {#if errorTerminal}<EstadoVacio tipo="error" titulo="No se pudo abrir la terminal" detalle={errorTerminal} />{/if}
    {#if tarea}<div class="aviso-corrida" class:centrado={nav.pestana === 'chat'} hidden={enPortada || nav.pestana !== 'chat' && nav.pestana !== 'fases'}><CorridaDetenida objetivo={tarea} /></div>{/if}
    <div class="cuerpo-proyecto" data-momento-contenido>
    <div class="vista desplazable-vista" class:codigo={nav.pestana === 'codigo'} class:area-tarea={tarea && nav.pestana === 'chat' && !enPortada} class:portada={enPortada} class:hoja-diseno={!enPortada && nav.pestana === 'diseno'} class:hoja-fases={!enPortada && nav.pestana === 'fases'} use:scrollSuave={{ delegar: true }}>
    {#if enPortada && !(verInforme && importacion)}
      {#key proyecto.id}<PortadaProyecto {proyecto} tareas={tareasProyecto} enfocada={idPrincipal} repo={contextoReal?.repo ?? ''} {nuevaTarea} elegir={elegirTarea} abrir={abrirTarea} />{/key}
    {:else if nav.pestana === 'codigo'}
      <LimiteVista mensaje="No se pudo abrir Código.">
      {#await import('../inspector/Inspector.svelte')}<CargaEscritorio mensaje="Cargando código…" />{:then modulo}
        <modulo.default repo={contextoReal?.repo ?? ''} modoInicial={nav.modoCodigo} alCambiar={modo => nav.modoCodigo = modo} revisionTarea={tarea ? revisionTarea : undefined} alElegirCarpeta={() => void elegirCarpeta()} />
      {/await}
      </LimiteVista>
    {:else if nav.pestana === 'diseno'}
      <div class="contenido-pestana">
        <LimiteVista mensaje="No se pudo abrir Diseño.">
          {#await import('../design/DesignMode.svelte')}<CargaEscritorio mensaje="Cargando diseño…" />{:then modulo}<modulo.default />{/await}
        </LimiteVista>
      </div>
    {:else if !tarea && verInforme && importacion}
      <LimiteVista mensaje="No se pudo abrir el informe de importación.">
        {#await import('$lib/modulos/importacion/InformeImportacion.svelte') then modulo}
          <modulo.default {proyecto} {importacion} />
        {/await}
      </LimiteVista>
    {:else if nav.pestana === 'fases'}<div class="contenido-pestana">
      {#key proyecto.id}<FasesProyecto {proyecto} {tarea} tareas={tareasProyecto} contexto={contextoReal} decision={decision?.id} {nuevaTarea} abrir={(id, fase) => abrirTarea(id, 'fases', fase)} />{/key}
    </div>
    {:else if nav.pestana === 'chat' && tarea}<div class="contenido-pestana"><ChatTarea comentariosPasados={comentariosPasados?.tarea === tarea.id ? comentariosPasados?.marca : undefined} /></div>
    {:else if nav.pestana === 'chat' && tareasUI.cargado}
      {#if tareasProyecto.length}
        <div class="elegir-tarea" aria-label="Tareas del proyecto">
          {#each tareasProyecto as fila (fila.id)}<button class="fila-escritorio" onclick={() => elegirTarea(fila.id)}>{fila.titulo}</button>{/each}
        </div>
      {:else}
        <VacioProyecto titulo="¿Qué querés construir?" detalle="Contalo con tus palabras. Quimera arma un plan y vos decidís si empieza.">
          <button class="control-vista primaria-vista" use:relleno onclick={() => nuevaTarea()}>Nueva tarea</button>
        </VacioProyecto>
      {/if}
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
  .vista.codigo { grid-template-rows:minmax(0,1fr); padding:0; overflow:hidden; }
  .vista.hoja-fases { padding:18px clamp(24px, 4cqi, 64px) 32px 58px; }
  .vista.hoja-diseno { grid-template-rows:minmax(0,1fr); padding:0; overflow:hidden; }
  .hoja-diseno .contenido-pestana { min-height:0; }
  .vista.portada { padding:0; overflow-x:hidden; }
  .vista.codigo > :global(*) { grid-area:1/1; }
  .elegir-tarea { min-width:0; }
  .aviso-corrida.centrado :global(:is(.detenida, p[role='alert'])) { inline-size:min(760px, 100% - 48px); margin-inline:auto; padding:16px 0 0; }
  .contenido-pestana { grid-area:1/1; min-width:0; }
  .vista.area-tarea { grid-template-rows:minmax(0,1fr); padding:0; overflow:hidden; }
  .area-tarea .contenido-pestana { min-height:0; }
</style>
