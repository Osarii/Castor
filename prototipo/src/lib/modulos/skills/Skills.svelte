<script lang="ts">
  import { untrack } from 'svelte';
  import { suave } from '$lib/ui/transicion';
  import { nav, proyectos } from '$lib/estado';
  import Icono from '$lib/ui/Icono.svelte';
  import CatalogoBiblioteca from './CatalogoBiblioteca.svelte';
  import EmpresasBiblioteca from './EmpresasBiblioteca.svelte';
  import ExploradorGithub from './ExploradorGithub.svelte';
  import InstaladosBiblioteca from './InstaladosBiblioteca.svelte';
  import ModalAprobacionInstalacion from './ModalAprobacionInstalacion.svelte';
  import RankingsBiblioteca from './RankingsBiblioteca.svelte';
  import { limpiarErrorBiblioteca } from './catalogoServicio';
  import {
    NOTA_ALMACENAMIENTO_QUIMERA,
    resolverProyectoDestino,
    type ContextoInstalacionUi,
    type ElementoInstalado,
    type PropuestaInstalacion,
    type ProyectoDestino,
    type RespuestaInstalados,
  } from './instalacionModelo';
  import { servicioInstalacion } from './instalacionServicio';

  type SeccionPanel = 'catalogo' | 'rankings' | 'empresas' | 'instalados' | 'github';
  const enTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

  let seccion = $state<SeccionPanel>('catalogo');
  let seleccionManualId = $state<string | null>(null);

  let respuestaInstalados = $state<RespuestaInstalados | null>(null);
  let cargandoInstalados = $state(false);
  let errorInstalados = $state('');

  let preparandoId = $state<string | null>(null);
  let propuestaActiva = $state<PropuestaInstalacion | null>(null);
  let errorInstalacion = $state('');
  let avisoInstalacion = $state('');
  let focoInstaladoId = $state<string | null>(null);
  let turnoInstalados = 0;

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

  async function cargarInstalados(proyectoId: string | null = proyectoActivo?.id ?? null) {
    const actual = ++turnoInstalados;
    if (!proyectoId) {
      respuestaInstalados = null;
      errorInstalados = '';
      cargandoInstalados = false;
      return;
    }
    cargandoInstalados = true;
    errorInstalados = '';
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

  $effect(() => {
    const proyectoId = proyectoActivo?.id ?? null;
    untrack(() => {
      errorInstalacion = '';
      avisoInstalacion = '';
      if (!proyectoId) {
        respuestaInstalados = null;
        errorInstalados = '';
        return;
      }
      if (enTauri) void cargarInstalados(proyectoId);
    });
  });

  async function solicitarInstalacion(id: string, esActualizacion: boolean) {
    if (!proyectoActivo) {
      errorInstalacion = 'Crea o selecciona un proyecto antes de instalar.';
      return;
    }
    if (preparandoId) return;
    preparandoId = id;
    errorInstalacion = '';
    avisoInstalacion = '';
    try {
      const propuesta = await servicioInstalacion().prepararInstalacion(proyectoActivo.id, id, {
        proyectoNombre: proyectoActivo.nombre,
        forzarCatalogo: esActualizacion,
      });
      propuestaActiva = propuesta;
    } catch (e) {
      errorInstalacion = limpiarErrorBiblioteca(
        e,
        'No se pudieron descargar los archivos para revisar la instalación.',
      );
    } finally {
      preparandoId = null;
    }
  }

  function alAprobarInstalacion(instalado: ElementoInstalado) {
    const fueActualizacion = propuestaActiva?.esActualizacion === true;
    propuestaActiva = null;
    avisoInstalacion = fueActualizacion
      ? `Se actualizó «${instalado.name}» en ${proyectoActivo?.nombre ?? 'el proyecto'}.`
      : `Se instaló «${instalado.name}» en ${proyectoActivo?.nombre ?? 'el proyecto'}.`;
    if (seccion === 'instalados') focoInstaladoId = instalado.id;
    if (proyectoActivo) void cargarInstalados(proyectoActivo.id);
  }

  async function quitarElemento(id: string) {
    if (!proyectoActivo) return;
    const quitado = await servicioInstalacion().quitarInstalado(proyectoActivo.id, id);
    if (quitado) {
      avisoInstalacion = `Se quitó el elemento de ${proyectoActivo.nombre}.`;
    }
    await cargarInstalados(proyectoActivo.id);
  }

  function abrirEnInstalados(id: string) {
    focoInstaladoId = id;
    seccion = 'instalados';
    if (proyectoActivo && !respuestaInstalados && !cargandoInstalados) {
      void cargarInstalados(proyectoActivo.id);
    }
  }

  function irAInstalados() {
    seccion = 'instalados';
    if (proyectoActivo) void cargarInstalados(proyectoActivo.id);
  }

  const contextoInstalacion = $derived<ContextoInstalacionUi>({
    proyecto: proyectoActivo,
    instaladosPorId,
    preparandoId,
    alSolicitarInstalacion: (id, esActualizacion) => { void solicitarInstalacion(id, esActualizacion); },
    alVerInstalado: abrirEnInstalados,
  });
</script>

<section class="panel-skills" aria-label="Skills y plugins">
  <header class="cabecera">
    <div class="intro">
      <h2>Skills y plugins</h2>
      <p>
        Explora el catálogo completo, consulta rankings y colecciones por empresa, o instala skills,
        agentes y comandos por proyecto revisando todos sus archivos.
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
      <button type="button" class="b" aria-pressed={seccion === 'github'} onclick={() => { seccion = 'github'; }}>
        <Icono nombre="globo" />
        Explorar GitHub
      </button>
    </nav>
  </header>

  <div class="barra-proyecto" aria-label="Proyecto destino de instalación">
    {#if listaProyectos.length > 0 && proyectoActivo}
      <label class="selector-proyecto">
        <span>Proyecto destino</span>
        <select
          value={proyectoActivo.id}
          onchange={(e) => { seleccionManualId = (e.currentTarget as HTMLSelectElement).value; }}
        >
          {#each listaProyectos as p (p.id)}
            <option value={p.id}>{p.nombre}</option>
          {/each}
        </select>
      </label>
      <span class="nota">{NOTA_ALMACENAMIENTO_QUIMERA}</span>
    {:else}
      <span class="nota">
        Sin proyecto activo: crea o abre un proyecto para instalar skills, agentes o comandos.
        {NOTA_ALMACENAMIENTO_QUIMERA}
      </span>
    {/if}
  </div>

  {#if errorInstalacion}
    <div class="banda" role="alert" transition:suave|global>
      <Icono nombre="alerta" />
      <div class="tx">
        <strong>No se pudo preparar la instalación</strong>
        <span>{errorInstalacion}</span>
      </div>
      <button type="button" class="b chico fantasma" onclick={() => { errorInstalacion = ''; }}>Cerrar</button>
    </div>
  {/if}

  {#if avisoInstalacion}
    <div class="banda aviso" role="status" transition:suave|global>
      <Icono nombre="hecho" />
      <div class="tx">
        <strong>Biblioteca actualizada</strong>
        <span>{avisoInstalacion}</span>
      </div>
      {#if seccion !== 'instalados'}
        <button type="button" class="b chico" onclick={irAInstalados}>Ver Mis instalados</button>
      {/if}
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
  {:else}
    <ExploradorGithub />
  {/if}

  {#if propuestaActiva}
    <ModalAprobacionInstalacion
      propuesta={propuestaActiva}
      alAprobar={alAprobarInstalacion}
      alCancelar={() => { propuestaActiva = null; }}
    />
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
