<script lang="ts">
  import { interfaz } from '$lib/shell/escritorio.svelte';
  import PaginaHerramienta from '$lib/ui/pagina/PaginaHerramienta.svelte';
  import TarjetaMetrica from '$lib/ui/pagina/TarjetaMetrica.svelte';
  import ComoFunciona from '$lib/ui/pagina/ComoFunciona.svelte';
  import { untrack } from 'svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import DetalleElemento from './DetalleElemento.svelte';
  import InspectorBiblioteca from './InspectorBiblioteca.svelte';
  import TarjetaCatalogo from './TarjetaCatalogo.svelte';
  import {
    formatearFechaUnix,
    tiposExtra,
    tiposPrincipales,
    type DetalleElemento as DetalleDatos,
    type FiltroSeguridad,
    type FiltroTipo,
    type RespuestaCatalogo,
    type FiltroCatalogo,
  } from './catalogoModelo';
  import { limpiarErrorBiblioteca, servicioCatalogo } from './catalogoServicio';
  import { GRUPOS_CATALOGO, type FiltroGrupo } from './gruposModelo';
  import { rangoCatalogo } from './catalogoPaginaModelo';
  import MostrarBloqueadas from './MostrarBloqueadas.svelte';
  import type { ContextoInstalacionUi } from './instalacionModelo';

  let {
    alIrAGithub,
    alActualizar,
    contextoInstalacion,
  }: {
    alIrAGithub: () => void;
    alActualizar: () => void;
    contextoInstalacion?: ContextoInstalacionUi;
  } = $props();
  const LIMITE_PAGINA = 48;
  let tipo = $state<FiltroTipo>('todos');
  let grupo = $state<FiltroGrupo>('todas');
  let seguridad = $state<FiltroSeguridad>('todos');
  let texto = $state('');
  let mostrarBloqueadas = $state(false);
  let pagina = $state(1);

  let respuesta = $state<RespuestaCatalogo | null>(null);
  const filtro = $derived<FiltroCatalogo>({ tipo, grupo, seguridad, texto, pagina, limite: LIMITE_PAGINA, mostrarBloqueadas });
  let cargando = $state(false);
  let error = $state('');

  let filaOrigen = $state<HTMLButtonElement>();
  let listaElementos = $state<HTMLElement>();
  let teclado = $state(true);
  let seleccionId = $state<string | null>(null);
  let detalle = $state<DetalleDatos | null>(null);
  let cargandoDetalle = $state(false);
  let errorDetalle = $state('');

  let turnoLista = 0;
  let turnoDetalle = 0;

  async function cargarCatalogo(forzar = false, consulta = filtro) {
    const actual = ++turnoLista;
    cargando = true;
    error = '';
    try {
      const nueva = await servicioCatalogo().consultarCatalogo(consulta, forzar);
      if (actual !== turnoLista) return;
      respuesta = nueva;
      if (forzar && !nueva.desdeCache) alActualizar();
      if (seleccionId && !nueva.items.some(item => item.id === seleccionId)) cerrarDetalle();
    } catch (e) {
      if (actual === turnoLista) {
        error = limpiarErrorBiblioteca(e, 'No se pudo cargar el catálogo de aitmpl.com.');
      }
    } finally {
      if (actual === turnoLista) cargando = false;
    }
  }

  async function abrirDetalle(id: string, evento?: MouseEvent) {
    if (evento?.currentTarget instanceof HTMLButtonElement) {
      filaOrigen = evento.currentTarget;
      teclado = evento.detail === 0;
    } else {
      teclado = true;
    }
    if (seleccionId !== id) detalle = null;
    seleccionId = id;
    const actual = ++turnoDetalle;
    cargandoDetalle = true;
    errorDetalle = '';
    try {
      const datos = await servicioCatalogo().obtenerDetalle(id);
      if (actual === turnoDetalle) detalle = datos;
    } catch (e) {
      if (actual === turnoDetalle) {
        detalle = null;
        errorDetalle = limpiarErrorBiblioteca(e, 'No se pudo cargar el detalle del elemento.');
      }
    } finally {
      if (actual === turnoDetalle) cargandoDetalle = false;
    }
  }

  function cerrarDetalle() {
    ++turnoDetalle;
    seleccionId = null;
    detalle = null;
    errorDetalle = '';
    cargandoDetalle = false;
    if (listaElementos?.closest('.cuerpo')?.contains(document.activeElement)) {
      (filaOrigen?.isConnected ? filaOrigen : listaElementos?.querySelector<HTMLButtonElement>('button[data-fila]'))?.focus();
    }
    filaOrigen = undefined;
  }

  function elegirTipo(nuevo: FiltroTipo) {
    if (tipo === nuevo) return;
    tipo = nuevo;
    pagina = 1;
  }

  function elegirGrupo(nuevo: FiltroGrupo) {
    if (grupo === nuevo) return;
    grupo = nuevo;
    pagina = 1;
  }

  $effect(() => {
    const solicitud = interfaz.skill;
    if (!solicitud) return;
    untrack(() => {
      interfaz.skill = undefined;
      texto = solicitud.nombre;
      tipo = 'skills';
      grupo = 'todas';
      pagina = 1;
      void abrirDetalle(solicitud.id);
    });
  });

  function limpiarFiltros() {
    tipo = 'todos';
    grupo = 'todas';
    seguridad = 'todos';
    texto = '';
    mostrarBloqueadas = false;
    pagina = 1;
  }

  function irAPagina(nueva: number) {
    const destino = Math.max(1, Math.min(totalPaginas, nueva));
    if (destino === paginaActual) return;
    pagina = destino;
  }

  function estadoEnProyecto(id: string): 'instalado' | 'activo' | 'apagado' | null {
    if (!contextoInstalacion) return null;
    if (contextoInstalacion.instaladosPorId[id]) return 'instalado';
    const ref = contextoInstalacion.reforzado?.reforzadosPorId[id];
    if (ref) return ref.activo ? 'activo' : 'apagado';
    return null;
  }

  const hayFiltrosActivos = $derived(
    tipo !== 'todos' || grupo !== 'todas' || seguridad !== 'todos' || texto.trim() !== '' || mostrarBloqueadas,
  );

  const tiposVisibles = $derived([
    ...tiposPrincipales,
    ...tiposExtra.filter(t => (respuesta?.conteos[t.id] ?? 0) > 0),
  ]);

  const conteosPorGrupo = $derived(respuesta?.conteosGrupo ?? {});
  const gruposVisibles = $derived(GRUPOS_CATALOGO.filter(g => (conteosPorGrupo[g.id] ?? 0) > 0 || grupo === g.id));
  const totalPorGrupos = $derived(Object.values(conteosPorGrupo).reduce((total, n) => total + n, 0));
  const totalPaginas = $derived(respuesta?.totalPaginas ?? 1);
  const paginaActual = $derived(respuesta?.pagina ?? 1);
  const rango = $derived(rangoCatalogo(respuesta));

  $effect(() => {
    const consulta = filtro;
    untrack(() => { void cargarCatalogo(false, consulta); });
    return () => { ++turnoLista; };
  });
</script>

<PaginaHerramienta cabeceraLocal titulo="Catálogo" ocupado={cargando}>
    {#snippet metricas()}
      <TarjetaMetrica etiqueta="Elementos" valor={respuesta?.totalCatalogo} />
      <TarjetaMetrica etiqueta="Coincidencias" valor={respuesta?.totalFiltrados} />
      <TarjetaMetrica etiqueta="Categorías" valor={respuesta?.categorias.length} />
    {/snippet}
<section class="catalogo" aria-label="Catálogo completo de la biblioteca">
  <div class="resumen-fuente tarjeta">
    <div class="meta-fuente" aria-live="polite" aria-atomic="true">
      <p><strong>{respuesta?.fuente || "Catálogo de componentes"}</strong></p>
      {#if respuesta}
        <p class="nota">
          {respuesta.desdeCache ? 'Caché local' : 'Catálogo actualizado'} ·
          {formatearFechaUnix(respuesta.actualizadoEn)} ·
          {respuesta.totalCatalogo.toLocaleString('es-CR')} elementos.
        </p>
      {/if}
    </div>
    <button type="button" class="b chico" disabled={cargando} onclick={() => cargarCatalogo(true)}>
      <Icono nombre="girando" clase={cargando ? 'gira' : ''} />
      Actualizar catálogo
    </button>
  </div>

  <ComoFunciona><p>Los datos provienen de aitmpl.com. Las descargas corresponden a las instalaciones registradas por ese catálogo.</p></ComoFunciona>
  {#if respuesta?.aviso}
    <div class="banda aviso" role="status">
      <Icono nombre="alerta" />
      <div class="tx">
        <strong>Aviso del catálogo</strong>
        <span>{respuesta.aviso}</span>
      </div>
    </div>
  {/if}

  <nav class="tipos" aria-label="Tipos del catálogo">
    <button type="button" class="b chico" aria-pressed={tipo === 'todos'} onclick={() => elegirTipo('todos')}>
      Todos
      {#if respuesta}<span class="cuenta mono">{respuesta.totalCatalogo.toLocaleString('es-CR')}</span>{/if}
    </button>
    {#each tiposVisibles as t (t.id)}
      {@const totalTipo = respuesta?.conteos[t.id] ?? 0}
      <button type="button" class="b chico" aria-pressed={tipo === t.id} onclick={() => elegirTipo(t.id)}>
        {t.nombre}
        {#if respuesta}<span class="cuenta mono">{totalTipo.toLocaleString('es-CR')}</span>{/if}
      </button>
    {/each}
  </nav>

  {#if respuesta}
    <nav class="grupos" aria-label="Categorías del catálogo">
      <button type="button" class="b chico" aria-pressed={grupo === 'todas'} onclick={() => elegirGrupo('todas')}>
        Todas
        <span class="cuenta mono">{totalPorGrupos.toLocaleString('es-CR')}</span>
      </button>
      {#each gruposVisibles as g (g.id)}
        <button
          type="button"
          class="b chico"
          title={g.descripcion}
          aria-pressed={grupo === g.id}
          onclick={() => elegirGrupo(g.id)}
        >
          <Icono nombre={g.icono} />
          {g.nombre}
          <span class="cuenta mono">{(conteosPorGrupo[g.id] ?? 0).toLocaleString('es-CR')}</span>
        </button>
      {/each}
    </nav>
  {/if}

  <form class="controles" onsubmit={e => e.preventDefault()} aria-label="Buscar y filtrar catálogo">
    <div class="campo buscador">
      <label for="busqueda-biblioteca">Buscar en el catálogo</label>
      <div class="entrada">
        <Icono nombre="buscar" />
        <input
          id="busqueda-biblioteca"
          type="search"
          bind:value={texto}
          oninput={() => { pagina = 1; }}
          maxlength="120"
          placeholder="Nombre, resumen en español, autor o etiqueta"
        />
        {#if texto}
          <button type="button" onclick={() => { texto = ''; pagina = 1; }} aria-label="Limpiar búsqueda">
            <Icono nombre="cerrar" />
          </button>
        {/if}
      </div>
    </div>

    <div class="campo filtro">
      <label for="seguridad-biblioteca">Revisión de seguridad</label>
      <select
        id="seguridad-biblioteca"
        bind:value={seguridad}
        disabled={cargando}
        onchange={() => { pagina = 1; }}
      >
        <option value="todos">Todas</option>
        <option value="SAFE">Revisado (SAFE)</option>
        <option value="CAUTION">Precaución</option>
        <option value="DO_NOT_INSTALL">Bloqueado (DO_NOT_INSTALL)</option>
        <option value="sin_revision">Sin revisión</option>
      </select>
    </div>
    <MostrarBloqueadas cantidad={respuesta?.bloqueadas ?? 0} activo={mostrarBloqueadas}
      alCambiar={activo => { mostrarBloqueadas = activo; pagina = 1; }} />
  </form>

  {#if error && !respuesta}
    <div class="banda" role="alert">
      <Icono nombre="alerta" />
      <div class="tx">
        <strong>No se pudo abrir el catálogo de aitmpl.com</strong>
        <span>{error}</span>
      </div>
      <div class="acciones-error">
        <button type="button" class="b chico" onclick={() => cargarCatalogo(true)}>Reintentar</button>
        <button type="button" class="b chico primario" onclick={alIrAGithub}>Explorar en GitHub</button>
      </div>
    </div>
  {:else if error}
    <div class="banda" role="alert">
      <Icono nombre="alerta" />
      <div class="tx">
        <strong>Catálogo sin actualizar</strong>
        <span>{error}</span>
      </div>
      <button type="button" class="b chico" onclick={() => cargarCatalogo(true)}>Reintentar</button>
    </div>
  {/if}

  {#if cargando && !respuesta}
    <div class="esqueleto esqueleto-lista" role="status" aria-label="Cargando catálogo">
      <i></i><i></i><i></i><i></i>
    </div>
  {:else if respuesta}
    <div class="barra-resultados">
      <p class="nota" aria-live="polite">
        {#if respuesta.totalFiltrados === 0}
          Sin coincidencias para los filtros actuales.
        {:else}
          Mostrando {rango.desde.toLocaleString('es-CR')}–{rango.hasta.toLocaleString('es-CR')} de {respuesta.totalFiltrados.toLocaleString('es-CR')}
        {/if}
      </p>
      {#if cargando}
        <span class="nota" role="status">Actualizando…</span>
      {/if}
    </div>

    <div class="cuerpo" class:con-detalle={seleccionId !== null}>
      <div class="columna-lista" bind:this={listaElementos}>
        {#if respuesta.totalFiltrados === 0}
          <Tarjeta><EstadoVacio icono="buscar" titulo="Sin resultados en el catálogo"
            detalle="Cambia la búsqueda, la categoría o el filtro de seguridad.">
            {#if hayFiltrosActivos}<button class="control-vista" onclick={limpiarFiltros}>Limpiar filtros</button>
            {:else}<button class="control-vista" onclick={() => cargarCatalogo(true)}>Actualizar catálogo</button>{/if}
          </EstadoVacio></Tarjeta>
        {:else}
          <ul class="rejilla-biblioteca" use:navegarFilas={'button[data-fila]'} aria-busy={cargando}>
            {#each respuesta.items as item (item.id)}
              <TarjetaCatalogo
                nombre={item.name}
                archivosCantidad={item.archivosCantidad}
                bytesTotales={item.bytesTotales}
                tipo={item.tipo}
                resumen={item.resumenEs ?? item.descriptionCorta}
                skillspector={item.skillspector}
                descargas={item.downloads}
                estadoProyecto={estadoEnProyecto(item.id)}
                activo={seleccionId === item.id}
                alAbrir={e => abrirDetalle(item.id, e)}
              />
            {/each}
          </ul>

          {#if totalPaginas > 1}
            <nav class="paginacion" aria-label="Paginación del catálogo">
              <button
                type="button"
                class="b chico"
                disabled={cargando || paginaActual <= 1}
                onclick={() => irAPagina(paginaActual - 1)}
              >
                <Icono nombre="atras" />
                Anterior
              </button>
              <span class="nota mono">
                Página {paginaActual} de {totalPaginas}
              </span>
              <button
                type="button"
                class="b chico"
                disabled={cargando || paginaActual >= totalPaginas}
                onclick={() => irAPagina(paginaActual + 1)}
              >
                Siguiente
                <Icono nombre="sig" />
              </button>
            </nav>
          {/if}
        {/if}
      </div>

      {#if seleccionId !== null}
        {#key seleccionId}
          <InspectorBiblioteca {teclado} enfocar={teclado && !!filaOrigen} alCerrar={cerrarDetalle}>
            <DetalleElemento
              {detalle}
              {cargandoDetalle}
              {errorDetalle}
              {contextoInstalacion}
              alCerrar={cerrarDetalle}
              alReintentarDetalle={() => { if (seleccionId) void abrirDetalle(seleccionId); }}
            />
          </InspectorBiblioteca>
        {/key}
      {/if}
    </div>
  {/if}
</section>
</PaginaHerramienta>

<style>
  .catalogo { display: grid; gap: 0.875rem; min-width: 0; color: var(--txt); }
  p { margin: 0; }
  p { color: var(--txt2); line-height: 1.5; overflow-wrap: anywhere; }
  .resumen-fuente {
    display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between;
    gap: 0.55rem 1rem; padding: 0.75rem 0.95rem;
  }
  .meta-fuente { display: grid; gap: 0.2rem; min-width: 0; flex: 1 1 18rem; }
  .tipos, .grupos { display: flex; flex-wrap: wrap; gap: 0.4rem; }
  .controles {
    display: grid; grid-template-columns: minmax(14rem, 1.8fr) minmax(11rem, 1fr);
    gap: 0.65rem; align-items: end;
  }
  .controles select { height: 36px; width: 100%; }
  .acciones-error { display: flex; flex-wrap: wrap; gap: 0.4rem; }
  .barra-resultados { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.5rem; }
  .columna-lista { display: grid; gap: 0.75rem; min-width: 0; }
  .paginacion { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.65rem; padding-top: 0.25rem; }
  @container biblioteca (max-width: 560px) {
    .controles { grid-template-columns: minmax(0, 1fr); }
  }
  @media (max-width: 560px) { .controles { grid-template-columns: minmax(0, 1fr); } }
</style>
