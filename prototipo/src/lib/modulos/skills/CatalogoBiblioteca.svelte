<script lang="ts">
  import { plegable } from '$lib/ui/transicion';
  import { interfaz } from '$lib/shell/escritorio.svelte';
  import { untrack } from 'svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import IndicadorDespliegue from '$lib/ui/pagina/IndicadorDespliegue.svelte';
  import PaginaQuimera from '$lib/ui/pagina/PaginaQuimera.svelte';
  import VacioPagina from '$lib/ui/pagina/VacioPagina.svelte';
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
  let ayudaAbierta = $state(false);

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
    if (listaElementos?.closest('.vista-dividida')?.contains(document.activeElement)) {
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
<div class="vista-dividida" class:con-detalle={seleccionId !== null}>
  <PaginaQuimera etiqueta="Catálogo completo de la biblioteca">
    <section class="catalogo" aria-label="Catálogo completo de la biblioteca">
      <header class="cabecera-seccion">
        <div class="titulo-linea">
          <h1>Catálogo</h1>
          <p class="resumen-callado" aria-live="polite" aria-atomic="true">
            <strong>{respuesta?.fuente || 'Catálogo de componentes'}</strong>
            {#if respuesta}
              · {respuesta.desdeCache ? 'Caché local' : 'Catálogo actualizado'}
              · {formatearFechaUnix(respuesta.actualizadoEn)}
              · {respuesta.totalCatalogo.toLocaleString('es-CR')} elementos
              · {respuesta.totalFiltrados.toLocaleString('es-CR')} coincidencias
              · {respuesta.categorias.length.toLocaleString('es-CR')} categorías
            {/if}
          </p>
        </div>
        <BotonPagina variante="suave" tamano="fila" disabled={cargando} ocupado={cargando} textoOcupado="Actualizando…" onclick={() => cargarCatalogo(true)}>
          Actualizar catálogo
        </BotonPagina>
      </header>

      {#if respuesta?.aviso}
        <p class="aviso-linea" role="status"><strong>Aviso del catálogo:</strong> {respuesta.aviso}</p>
      {/if}

      <form class="filtros-linea" onsubmit={e => e.preventDefault()} aria-label="Buscar y filtrar catálogo">
        <div class="buscador">
          <Icono nombre="buscar" tamano={16} />
          <input
            id="busqueda-biblioteca"
            type="search"
            aria-label="Buscar en el catálogo"
            bind:value={texto}
            oninput={() => { pagina = 1; }}
            maxlength="120"
            placeholder="Buscar por nombre, resumen, autor o etiqueta"
          />
          {#if texto}
            <button type="button" class="limpiar-btn" onclick={() => { texto = ''; pagina = 1; }} aria-label="Limpiar búsqueda">
              <Icono nombre="cerrar" tamano={14} />
            </button>
          {/if}
        </div>

        <select
          id="tipo-biblioteca"
          aria-label="Filtrar por tipo"
          value={tipo}
          onchange={(e) => elegirTipo(e.currentTarget.value as FiltroTipo)}
        >
          <option value="todos">Todos los tipos{respuesta ? ` (${respuesta.totalCatalogo.toLocaleString('es-CR')})` : ''}</option>
          {#each tiposVisibles as t (t.id)}
            <option value={t.id}>{t.nombre}{respuesta ? ` (${(respuesta.conteos[t.id] ?? 0).toLocaleString('es-CR')})` : ''}</option>
          {/each}
        </select>

        {#if respuesta}
          <select
            id="grupo-biblioteca"
            aria-label="Filtrar por categoría"
            value={grupo}
            onchange={(e) => elegirGrupo(e.currentTarget.value as FiltroGrupo)}
          >
            <option value="todas">Todas las categorías ({totalPorGrupos.toLocaleString('es-CR')})</option>
            {#each gruposVisibles as g (g.id)}
              <option value={g.id}>{g.nombre} ({(conteosPorGrupo[g.id] ?? 0).toLocaleString('es-CR')})</option>
            {/each}
          </select>
        {/if}

        <select
          id="seguridad-biblioteca"
          aria-label="Revisión de seguridad"
          bind:value={seguridad}
          disabled={cargando}
          onchange={() => { pagina = 1; }}
        >
          <option value="todos">Seguridad: todas</option>
          <option value="SAFE">Revisado (SAFE)</option>
          <option value="CAUTION">Precaución</option>
          <option value="DO_NOT_INSTALL">Bloqueado (DO_NOT_INSTALL)</option>
          <option value="sin_revision">Sin revisión</option>
        </select>

        <MostrarBloqueadas cantidad={respuesta?.bloqueadas ?? 0} activo={mostrarBloqueadas}
          alCambiar={activo => { mostrarBloqueadas = activo; pagina = 1; }} />
      </form>

      {#if error && !respuesta}
        <div class="aviso-error" role="alert">
          <div class="tx">
            <strong><Icono nombre="alerta" tamano={15} /> No se pudo abrir el catálogo de aitmpl.com</strong>
            <span>{error}</span>
          </div>
          <div class="acciones-error">
            <BotonPagina variante="suave" tamano="fila" onclick={() => cargarCatalogo(true)}>Reintentar</BotonPagina>
            <BotonPagina variante="lleno" tamano="fila" onclick={alIrAGithub}>Explorar en GitHub</BotonPagina>
          </div>
        </div>
      {:else if error}
        <div class="aviso-error" role="alert">
          <div class="tx">
            <strong><Icono nombre="alerta" tamano={15} /> Catálogo sin actualizar</strong>
            <span>{error}</span>
          </div>
          <BotonPagina variante="suave" tamano="fila" onclick={() => cargarCatalogo(true)}>Reintentar</BotonPagina>
        </div>
      {/if}

      {#if cargando && !respuesta}
        <div class="silueta-lista" role="status" aria-label="Cargando catálogo">
          <i></i><i></i><i></i><i></i><i></i>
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
          {#if hayFiltrosActivos}
            <BotonPagina variante="discreto" tamano="fila" onclick={limpiarFiltros}>Limpiar filtros</BotonPagina>
          {/if}
        </div>

        <div class="columna-lista" bind:this={listaElementos}>
          {#if respuesta.totalFiltrados === 0}
            <VacioPagina frase="Sin resultados en el catálogo. Probá cambiar la búsqueda, la categoría o el filtro de seguridad.">
              {#snippet accion()}
                {#if hayFiltrosActivos}
                  <BotonPagina variante="suave" tamano="fila" onclick={limpiarFiltros}>Limpiar filtros</BotonPagina>
                {:else}
                  <BotonPagina variante="suave" tamano="fila" onclick={() => cargarCatalogo(true)}>Actualizar catálogo</BotonPagina>
                {/if}
              {/snippet}
            </VacioPagina>
          {:else}
            <ul class="lista-plana" use:navegarFilas={'button[data-fila]'} aria-busy={cargando}>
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
                <BotonPagina variante="suave" tamano="fila" disabled={cargando || paginaActual <= 1} onclick={() => irAPagina(paginaActual - 1)}>
                  <Icono nombre="atras" tamano={15} />
                  Anterior
                </BotonPagina>
                <span class="nota">Página {paginaActual} de {totalPaginas}</span>
                <BotonPagina variante="suave" tamano="fila" disabled={cargando || paginaActual >= totalPaginas} onclick={() => irAPagina(paginaActual + 1)}>
                  Siguiente
                  <Icono nombre="sig" tamano={15} />
                </BotonPagina>
              </nav>
            {/if}
          {/if}
        </div>
      {/if}

      <details use:plegable class="como-funciona" bind:open={ayudaAbierta}>
        <summary>
          <span>Cómo funciona</span>
          <IndicadorDespliegue abierto={ayudaAbierta} />
        </summary>
        <p class="como-texto">Los datos provienen de aitmpl.com. Las descargas corresponden a las instalaciones registradas por ese catálogo.</p>
      </details>
    </section>
  </PaginaQuimera>

  {#if seleccionId !== null}
    <div class="panel-inspector">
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
    </div>
  {/if}
</div>
<style>
  .vista-dividida { flex: 1; min-height: 0; min-width: 0; display: flex; } .panel-inspector { flex: 0 0 clamp(320px, 38%, 480px); min-width: 0; min-height: 0; overflow: auto; background: var(--hoy-fila); } .catalogo { display: grid; gap: 18px; min-width: 0; color: var(--txt); } .cabecera-seccion { display: flex; flex-wrap: wrap; align-items: flex-end; justify-content: space-between; gap: 10px 20px; } .titulo-linea { display: grid; gap: 4px; min-width: 0; flex: 1 1 20rem; } h1 { margin: 0; font: 700 clamp(28px, 3.8cqi, 42px)/1.05 var(--titulo); letter-spacing: -0.025em; color: var(--hoy-titulo); } .resumen-callado { margin: 0; font-size: 13px; color: var(--txt2); font-variant-numeric: tabular-nums; overflow-wrap: anywhere; } .resumen-callado strong { color: var(--txt); font-weight: 600; } .aviso-linea { margin: 0; padding: 10px 14px; border-radius: 10px; background: var(--hoy-fila); font-size: 13px; color: var(--txt2); } .aviso-linea strong { color: var(--txt); } .filtros-linea { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 10px; padding-bottom: 12px; border-bottom: 1px solid color-mix(in srgb, var(--linea) 65%, transparent); } .buscador { display: inline-flex; align-items: center; gap: 8px; flex: 1 1 16rem; min-width: 0; min-height: 34px; padding: 0 12px; border-radius: 17px; background: var(--hoy-suave); color: var(--txt2); } .buscador input { flex: 1; min-width: 0; padding: 6px 0; border: 0; background: transparent; color: var(--txt); font: 400 14px var(--sans); } .buscador input:focus-visible { outline: none; } .buscador:focus-within { outline: 2px solid var(--hoy-titulo); outline-offset: 2px; } .limpiar-btn { display: inline-grid; place-items: center; padding: 4px; border: 0; border-radius: 50%; background: transparent; color: var(--txt2); } .limpiar-btn:hover { background: var(--hoy-suave-hover); color: var(--txt); } .filtros-linea select { min-height: 34px; max-width: 15rem; padding: 4px 10px; border: 0; border-radius: 17px; background: var(--hoy-suave); color: var(--txt); font: 500 13px var(--sans); } .filtros-linea select:hover:not(:disabled) { background: var(--hoy-suave-hover); } .filtros-linea select:focus-visible { outline: 2px solid var(--hoy-titulo); outline-offset: 2px; } .aviso-error { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 10px 16px; padding: 12px 14px; border-radius: 12px; background: var(--hoy-fila); font-size: 14px; } .aviso-error .tx { display: grid; gap: 2px; flex: 1 1 16rem; min-width: 0; overflow-wrap: anywhere; } .aviso-error strong { display: flex; align-items: center; gap: 6px; color: var(--hoy-rojo-texto); } .aviso-error span { color: var(--txt2); font-size: 13px; } .acciones-error { display: flex; flex-wrap: wrap; gap: 8px; } .silueta-lista { display: grid; gap: 10px; } .silueta-lista i { display: block; height: 54px; border-radius: 12px; background: var(--hoy-suave); } .barra-resultados { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 16px; } .nota { margin: 0; font-size: 13px; color: var(--txt2); font-variant-numeric: tabular-nums; } .columna-lista { display: grid; gap: 12px; min-width: 0; } .lista-plana { list-style: none; margin: 0; padding: 0; display: grid; gap: 2px; } .paginacion { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 10px; padding-top: 8px; border-top: 1px solid color-mix(in srgb, var(--linea) 60%, transparent); } .como-funciona { padding-top: 12px; border-top: 1px solid color-mix(in srgb, var(--linea) 60%, transparent); font-size: 13px; color: var(--txt2); } .como-funciona summary { display: inline-flex; align-items: center; gap: 6px; list-style: none; font-weight: 600; cursor: default; } .como-funciona summary::-webkit-details-marker { display: none; } .como-texto { margin: 8px 0 0; max-width: 68ch; line-height: 1.5; }
  @container biblioteca (max-width: 820px) { .vista-dividida.con-detalle { flex-direction: column; } .panel-inspector { flex: 0 0 auto; max-height: 55vh; } }
  .con-detalle .buscador { flex-basis: 12rem; }
  @container (max-width: 600px) { .con-detalle .buscador { flex-basis: 100%; } }
  .filtros-linea select { field-sizing: content; width: auto; }
  #seguridad-biblioteca { field-sizing: content; width: auto; max-width: 100%; padding-inline-end: 16px; flex: 0 1 auto; }
  @container biblioteca (max-width: 560px) { .filtros-linea select { max-width: none; flex: 1 1 10rem; } }
</style>
