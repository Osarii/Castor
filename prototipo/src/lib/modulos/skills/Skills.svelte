<script lang="ts">
  import { untrack } from 'svelte';
  import { suave } from '$lib/ui/transicion';
  import { nav, proyectos } from '$lib/estado';
  import Icono from '$lib/ui/Icono.svelte';
  import CatalogoBiblioteca from './CatalogoBiblioteca.svelte';
  import EmpresasBiblioteca from './EmpresasBiblioteca.svelte';
  import ExploradorGithub from './ExploradorGithub.svelte';
  import InstaladosBiblioteca from './InstaladosBiblioteca.svelte';
  import ModalActivarReforzado from './ModalActivarReforzado.svelte';
  import ModalAprobacionInstalacion from './ModalAprobacionInstalacion.svelte';
  import ModalAprobacionReforzada from './ModalAprobacionReforzada.svelte';
  import RankingsBiblioteca from './RankingsBiblioteca.svelte';
  import ReforzadosBiblioteca from './ReforzadosBiblioteca.svelte';
  import { limpiarErrorBiblioteca } from './catalogoServicio';
  import {
    NOTA_ALMACENAMIENTO_QUIMERA, resolverProyectoDestino,
    type ContextoInstalacionUi, type ElementoInstalado, type PropuestaInstalacion,
    type ProyectoDestino, type RespuestaInstalados,
  } from './instalacionModelo';
  import { servicioInstalacion } from './instalacionServicio';
  import type { ContextoReforzadoUi, ElementoReforzado, PropuestaReforzada, RespuestaReforzados } from './reforzadoModelo';
  import { servicioReforzado } from './reforzadoServicio';

  type SeccionPanel = 'catalogo' | 'rankings' | 'empresas' | 'instalados' | 'reforzados' | 'github';
  const enTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

  let seccion = $state<SeccionPanel>('catalogo');
  let seleccionManualId = $state<string | null>(null);

  let respuestaInstalados = $state<RespuestaInstalados | null>(null);
  let cargandoInstalados = $state(false);
  let errorInstalados = $state('');
  let preparandoId = $state<string | null>(null);
  let propuestaActiva = $state<PropuestaInstalacion | null>(null);
  let focoInstaladoId = $state<string | null>(null);

  let respuestaReforzados = $state<RespuestaReforzados | null>(null);
  let cargandoReforzados = $state(false);
  let errorReforzados = $state('');
  let preparandoRefId = $state<string | null>(null);
  let propuestaRefActiva = $state<PropuestaReforzada | null>(null);
  let activarObjetivo = $state<ElementoReforzado | null>(null);
  let focoRefId = $state<string | null>(null);

  let errorInstalacion = $state('');
  let avisoInstalacion = $state('');
  let desactivandoId = $state<string | null>(null);
  let turnoInstalados = 0;
  let turnoReforzados = 0;

  const listaProyectos = $derived<ProyectoDestino[]>(
    proyectos.lista.map(p => ({ id: p.id, nombre: p.nombre })),
  );
  const proyectoActivo = $derived(
    resolverProyectoDestino(listaProyectos, nav.proyecto, seleccionManualId),
  );
  const instaladosPorId = $derived(
    Object.fromEntries(
      (respuestaInstalados?.elementos ?? []).map(el => [el.id, el]),
    ) as Record<string, ElementoInstalado>,
  );
  const reforzadosPorId = $derived(
    Object.fromEntries(
      (respuestaReforzados?.elementos ?? []).map(el => [el.id, el]),
    ) as Record<string, ElementoReforzado>,
  );

  async function cargarInstalados(proyectoId: string | null = proyectoActivo?.id ?? null) {
    const actual = ++turnoInstalados;
    if (!proyectoId) {
      respuestaInstalados = null; errorInstalados = ''; cargandoInstalados = false;
      return;
    }
    cargandoInstalados = true; errorInstalados = '';
    try {
      const datos = await servicioInstalacion().listarInstalados(proyectoId);
      if (actual === turnoInstalados) respuestaInstalados = datos;
    } catch (e) {
      if (actual === turnoInstalados) {
        respuestaInstalados = null;
        errorInstalados = limpiarErrorBiblioteca(e, 'No se pudo cargar «Mis instalados».');
      }
    } finally {
      if (actual === turnoInstalados) cargandoInstalados = false;
    }
  }

  async function cargarReforzados(proyectoId: string | null = proyectoActivo?.id ?? null) {
    const actual = ++turnoReforzados;
    if (!proyectoId) {
      respuestaReforzados = null; errorReforzados = ''; cargandoReforzados = false;
      return;
    }
    cargandoReforzados = true; errorReforzados = '';
    try {
      const datos = await servicioReforzado().listarReforzados(proyectoId);
      if (actual === turnoReforzados) respuestaReforzados = datos;
    } catch (e) {
      if (actual === turnoReforzados) {
        respuestaReforzados = null;
        errorReforzados = limpiarErrorBiblioteca(e, 'No se pudo cargar «MCPs y plugins».');
      }
    } finally {
      if (actual === turnoReforzados) cargandoReforzados = false;
    }
  }

  $effect(() => {
    const proyectoId = proyectoActivo?.id ?? null;
    untrack(() => {
      errorInstalacion = ''; avisoInstalacion = '';
      if (!proyectoId) {
        respuestaInstalados = null; errorInstalados = '';
        respuestaReforzados = null; errorReforzados = '';
        return;
      }
      if (enTauri) {
        void cargarInstalados(proyectoId);
        void cargarReforzados(proyectoId);
      }
    });
  });

  async function solicitarInstalacion(id: string, esActualizacion: boolean) {
    if (!proyectoActivo) { errorInstalacion = 'Crea o selecciona un proyecto antes de instalar.'; return; }
    if (preparandoId || preparandoRefId) return;
    preparandoId = id; errorInstalacion = ''; avisoInstalacion = '';
    try {
      propuestaActiva = await servicioInstalacion().prepararInstalacion(proyectoActivo.id, id, {
        proyectoNombre: proyectoActivo.nombre,
        forzarCatalogo: esActualizacion,
      });
    } catch (e) {
      errorInstalacion = limpiarErrorBiblioteca(e, 'No se pudieron descargar los archivos para revisar la instalación.');
    } finally {
      preparandoId = null;
    }
  }

  async function solicitarReforzado(id: string, esActualizacion: boolean) {
    if (!proyectoActivo) { errorInstalacion = 'Crea o selecciona un proyecto antes de revisar MCPs o plugins.'; return; }
    if (preparandoId || preparandoRefId) return;
    preparandoRefId = id; errorInstalacion = ''; avisoInstalacion = '';
    try {
      propuestaRefActiva = await servicioReforzado().prepararReforzado(proyectoActivo.id, id, {
        proyectoNombre: proyectoActivo.nombre,
        forzarCatalogo: esActualizacion,
      });
    } catch (e) {
      errorInstalacion = limpiarErrorBiblioteca(e, 'No se pudieron analizar los archivos del MCP o plugin.');
    } finally {
      preparandoRefId = null;
    }
  }

  function alAprobarInstalacion(instalado: ElementoInstalado) {
    const fueAct = propuestaActiva?.esActualizacion === true;
    propuestaActiva = null;
    avisoInstalacion = fueAct
      ? `Se actualizó «${instalado.name}» en ${proyectoActivo?.nombre ?? 'el proyecto'}.`
      : `Se instaló «${instalado.name}» en ${proyectoActivo?.nombre ?? 'el proyecto'}.`;
    if (seccion === 'instalados') focoInstaladoId = instalado.id;
    if (proyectoActivo) void cargarInstalados(proyectoActivo.id);
  }

  function alAprobarReforzado(instalado: ElementoReforzado) {
    const fueAct = propuestaRefActiva?.esActualizacion === true;
    propuestaRefActiva = null;
    avisoInstalacion = fueAct
      ? `Se actualizó «${instalado.name}» en estado apagado. Actívalo con segunda confirmación si deseas usarlo.`
      : `Se guardó «${instalado.name}» apagado por defecto en ${proyectoActivo?.nombre ?? 'el proyecto'}.`;
    if (seccion === 'reforzados') focoRefId = instalado.id;
    if (proyectoActivo) void cargarReforzados(proyectoActivo.id);
  }

  function alActivadoReforzado(activado: ElementoReforzado) {
    activarObjetivo = null;
    avisoInstalacion = `Se activó «${activado.name}» en ${proyectoActivo?.nombre ?? 'el proyecto'} (solo implementador de Claude dentro del aislamiento).`;
    if (proyectoActivo) void cargarReforzados(proyectoActivo.id);
  }

  async function desactivarReforzado(id: string) {
    if (!proyectoActivo || desactivandoId) return;
    desactivandoId = id;
    try {
      const el = await servicioReforzado().desactivarReforzado(proyectoActivo.id, id);
      avisoInstalacion = `Se desactivó «${el.name}» en ${proyectoActivo.nombre}.`;
      await cargarReforzados(proyectoActivo.id);
    } finally { desactivandoId = null; }
  }

  async function quitarElemento(id: string) {
    if (!proyectoActivo) return;
    const quitado = await servicioInstalacion().quitarInstalado(proyectoActivo.id, id);
    if (quitado) avisoInstalacion = `Se quitó el elemento de ${proyectoActivo.nombre}.`;
    await cargarInstalados(proyectoActivo.id);
  }

  async function quitarReforzado(id: string) {
    if (!proyectoActivo) return;
    const quitado = await servicioReforzado().quitarReforzado(proyectoActivo.id, id);
    if (quitado) avisoInstalacion = `Se quitó el MCP o plugin de ${proyectoActivo.nombre}.`;
    await cargarReforzados(proyectoActivo.id);
  }

  function abrirEnInstalados(id: string) {
    focoInstaladoId = id; seccion = 'instalados';
    if (proyectoActivo && !respuestaInstalados && !cargandoInstalados) void cargarInstalados(proyectoActivo.id);
  }

  function abrirEnReforzados(id: string) {
    focoRefId = id; seccion = 'reforzados';
    if (proyectoActivo && !respuestaReforzados && !cargandoReforzados) void cargarReforzados(proyectoActivo.id);
  }

  function irAInstalados() {
    seccion = 'instalados';
    if (proyectoActivo) void cargarInstalados(proyectoActivo.id);
  }

  function irAReforzados() {
    seccion = 'reforzados';
    if (proyectoActivo) void cargarReforzados(proyectoActivo.id);
  }

  const contextoReforzado = $derived<ContextoReforzadoUi>({
    proyecto: proyectoActivo,
    reforzadosPorId,
    preparandoId: preparandoRefId,
    alSolicitarRevision: (id, esAct) => { void solicitarReforzado(id, esAct); },
    alSolicitarActivacion: (el) => { activarObjetivo = el; },
    alDesactivar: (id) => {
      void desactivarReforzado(id).catch((e) => {
        errorInstalacion = limpiarErrorBiblioteca(e, 'No se pudo desactivar el MCP o plugin.');
      });
    },
    alVerReforzado: abrirEnReforzados,
  });

  const contextoInstalacion = $derived<ContextoInstalacionUi>({
    proyecto: proyectoActivo,
    instaladosPorId,
    preparandoId,
    alSolicitarInstalacion: (id, esAct) => { void solicitarInstalacion(id, esAct); },
    alVerInstalado: abrirEnInstalados,
    reforzado: contextoReforzado,
  });
</script>

<section class="panel-skills" aria-label="Skills y plugins">
  <header class="cabecera">
    <div class="intro">
      <h2>Skills y plugins</h2>
      <p>
        Explora el catálogo completo, instala skills, agentes y comandos por proyecto, o revisa MCPs
        y plugins con aprobación reforzada (apagados por defecto y dentro del aislamiento).
      </p>
    </div>
    <nav class="modos" aria-label="Origen de exploración">
      <button type="button" class="b" aria-pressed={seccion === 'catalogo'} onclick={() => { seccion = 'catalogo'; }}>
        <Icono nombre="libro" />
        Catálogo completo
      </button>
      <button type="button" class="b" aria-pressed={seccion === 'rankings'} onclick={() => { seccion = 'rankings'; }}>
        <Icono nombre="onda" />
        Rankings
      </button>
      <button type="button" class="b" aria-pressed={seccion === 'empresas'} onclick={() => { seccion = 'empresas'; }}>
        <Icono nombre="maletin" />
        Por empresa
      </button>
      <button type="button" class="b" aria-pressed={seccion === 'instalados'} onclick={irAInstalados}>
        <Icono nombre="descargar" />
        Mis instalados
        {#if respuestaInstalados && respuestaInstalados.elementos.length > 0}
          <span class="cuenta mono">{respuestaInstalados.elementos.length}</span>
        {/if}
      </button>
      <button type="button" class="b" aria-pressed={seccion === 'reforzados'} onclick={irAReforzados}>
        <Icono nombre="escudo" />
        MCPs y plugins
        {#if respuestaReforzados && respuestaReforzados.elementos.length > 0}
          <span class="cuenta mono">{respuestaReforzados.totalActivos}/{respuestaReforzados.elementos.length}</span>
        {/if}
      </button>
      <button type="button" class="b" aria-pressed={seccion === 'github'} onclick={() => { seccion = 'github'; }}>
        <Icono nombre="globo" />
        Explorar GitHub
      </button>
    </nav>
  </header>

  <div class="barra-proyecto" aria-label="Proyecto destino de instalación">
    {#if listaProyectos.length > 0 && proyectoActivo}
      <label class="selector-proyecto">
        <Icono nombre="maletin" />
        <span>Proyecto destino</span>
        <select value={proyectoActivo.id} onchange={(e) => { seleccionManualId = (e.currentTarget as HTMLSelectElement).value; }}>
          {#each listaProyectos as p (p.id)}
            <option value={p.id}>{p.nombre}</option>
          {/each}
        </select>
      </label>
      <span class="nota">{NOTA_ALMACENAMIENTO_QUIMERA}</span>
    {:else}
      <span class="nota">
        Sin proyecto activo: crea o abre un proyecto para instalar elementos. {NOTA_ALMACENAMIENTO_QUIMERA}
      </span>
    {/if}
  </div>

  {#if errorInstalacion}
    <div class="banda" role="alert" transition:suave|global>
      <Icono nombre="alerta" />
      <div class="tx"><strong>No se pudo preparar la revisión</strong><span>{errorInstalacion}</span></div>
      <button type="button" class="b chico fantasma" onclick={() => { errorInstalacion = ''; }}>Cerrar</button>
    </div>
  {/if}

  {#if avisoInstalacion}
    <div class="banda aviso" role="status" transition:suave|global>
      <Icono nombre="hecho" />
      <div class="tx"><strong>Biblioteca actualizada</strong><span>{avisoInstalacion}</span></div>
      <button type="button" class="b chico fantasma" onclick={() => { avisoInstalacion = ''; }}>Cerrar</button>
    </div>
  {/if}

  {#if seccion === 'catalogo'}
    <CatalogoBiblioteca alIrAGithub={() => { seccion = 'github'; }} {contextoInstalacion} />
  {:else if seccion === 'rankings'}
    <RankingsBiblioteca alIrAGithub={() => { seccion = 'github'; }} {contextoInstalacion} />
  {:else if seccion === 'empresas'}
    <EmpresasBiblioteca alIrAGithub={() => { seccion = 'github'; }} {contextoInstalacion} />
  {:else if seccion === 'instalados'}
    <InstaladosBiblioteca
      proyecto={proyectoActivo}
      respuesta={respuestaInstalados}
      cargando={cargandoInstalados}
      error={errorInstalados}
      {preparandoId}
      focoId={focoInstaladoId}
      alRecargar={() => { void cargarInstalados(); }}
      alSolicitarActualizacion={(id) => { void solicitarInstalacion(id, true); }}
      alQuitarElemento={quitarElemento}
      alIrACatalogo={() => { seccion = 'catalogo'; }}
      alLimpiarFoco={() => { focoInstaladoId = null; }}
    />
  {:else if seccion === 'reforzados'}
    <ReforzadosBiblioteca
      proyecto={proyectoActivo}
      respuesta={respuestaReforzados}
      cargando={cargandoReforzados}
      error={errorReforzados}
      preparandoId={preparandoRefId}
      focoId={focoRefId}
      alRecargar={() => { void cargarReforzados(); }}
      alSolicitarActualizacion={(id) => { void solicitarReforzado(id, true); }}
      alSolicitarActivacion={(el) => { activarObjetivo = el; }}
      alDesactivar={desactivarReforzado}
      alQuitarElemento={quitarReforzado}
      alIrACatalogo={() => { seccion = 'catalogo'; }}
      alLimpiarFoco={() => { focoRefId = null; }}
    />
  {:else}
    <ExploradorGithub />
  {/if}

  {#if propuestaActiva}
    <ModalAprobacionInstalacion propuesta={propuestaActiva} alAprobar={alAprobarInstalacion} alCancelar={() => { propuestaActiva = null; }} />
  {/if}
  {#if propuestaRefActiva}
    <ModalAprobacionReforzada propuesta={propuestaRefActiva} alAprobar={alAprobarReforzado} alCancelar={() => { propuestaRefActiva = null; }} />
  {/if}
  {#if activarObjetivo && proyectoActivo}
    <ModalActivarReforzado proyecto={proyectoActivo} elemento={activarObjetivo} alActivado={alActivadoReforzado} alCancelar={() => { activarObjetivo = null; }} />
  {/if}
</section>

<style>
  .panel-skills { display: grid; gap: 1rem; min-width: 0; color: var(--txt); }
  .cabecera { display: flex; flex-wrap: wrap; align-items: end; justify-content: space-between; gap: 0.75rem 1rem; padding-bottom: 0.75rem; border-bottom: 1px solid var(--linea); }
  .intro { display: grid; gap: 0.35rem; min-width: 0; }
  h2, p { margin: 0; }
  h2 { font-size: 1.25rem; }
  p { color: var(--txt2); line-height: 1.5; max-width: 72ch; }
  .modos { display: flex; flex-wrap: wrap; gap: 0.45rem; }
  .modos [aria-pressed='true'] { background: var(--sel); color: var(--pri-t); border-color: var(--pri); }
  .cuenta { color: var(--txt3); font-size: var(--f-etiqueta); }
  .barra-proyecto { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.5rem 1rem; padding: 0.55rem 0.85rem; border: 1px solid var(--linea); border-radius: var(--r-sm); background: var(--panel); }
  .selector-proyecto { display: flex; flex-wrap: wrap; align-items: center; gap: 0.5rem; font-size: var(--f-sec); font-weight: 600; color: var(--txt2); }
  .selector-proyecto select { height: 32px; min-width: 12rem; }
  .nota { font-size: var(--f-sec); color: var(--txt3); line-height: 1.45; }
</style>
