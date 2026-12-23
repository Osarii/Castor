<script lang="ts">
  import { plegable } from '$lib/ui/transicion';
  import { onMount } from 'svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import IndicadorDespliegue from '$lib/ui/pagina/IndicadorDespliegue.svelte';
  import PaginaQuimera from '$lib/ui/pagina/PaginaQuimera.svelte';
  import VacioPagina from '$lib/ui/pagina/VacioPagina.svelte';
  import MostrarBloqueadas from './MostrarBloqueadas.svelte';
  import InspectorBiblioteca from './InspectorBiblioteca.svelte';
  import BannerFuenteRankings from './BannerFuenteRankings.svelte';
  import DetalleElemento from './DetalleElemento.svelte';
  import FilaRanking from './FilaRanking.svelte';
  import type { DetalleElemento as DetalleDatos } from './catalogoModelo';
  import { limpiarErrorBiblioteca, servicioCatalogo } from './catalogoServicio';
  import {
    listasRanking,
    nombreListaRanking,
    resumirFuenteFecha,
    type ElementoRanking,
    type FiltroTipoRanking,
    type RespuestaRanking,
    type TipoRanking,
  } from './rankingsModelo';
  import { servicioRankings } from './rankingsServicio';
  import { esErrorSinConexion, iconoListaRanking, tiposFiltroRanking } from './rankingsUi';
  import type { ContextoInstalacionUi } from './instalacionModelo';

  let {
    alIrAGithub,
    contextoInstalacion,
  }: {
    alIrAGithub: () => void;
    contextoInstalacion?: ContextoInstalacionUi;
  } = $props();

  const LIMITES = [10, 25, 50] as const;

  let lista = $state<TipoRanking>('dia');
  let tipo = $state<FiltroTipoRanking>('todos');
  let limite = $state<number>(25);

  let respuesta = $state<RespuestaRanking | null>(null);
  let cargando = $state(false);
  let error = $state('');
  let sinConexion = $state(false);

  let filaOrigen = $state<HTMLButtonElement>();
  let listaElementos = $state<HTMLElement>();
  let teclado = $state(true);
  let seleccionId = $state<string | null>(null);
  let detalle = $state<DetalleDatos | null>(null);
  let cargandoDetalle = $state(false);
  let errorDetalle = $state('');

  let mostrarBloqueadas = $state(false);
  let ayudaAbierta = $state(false);
  let turnoLista = 0;
  let turnoDetalle = 0;

  async function cargarRanking(forzar = false) {
    const actual = ++turnoLista;
    const listaSolicitada = lista;
    cargando = true;
    error = '';
    try {
      const datos = await servicioRankings().consultarRanking(
        { lista: listaSolicitada, tipo, limite, mostrarBloqueadas },
        forzar,
      );
      if (actual === turnoLista) {
        respuesta = datos;
        if (tipo !== 'todos' && datos.tiposDisponibles.length > 0 && !datos.tiposDisponibles.includes(tipo)) {
          tipo = 'todos';
        }
      }
    } catch (e) {
      if (actual === turnoLista) {
        if (respuesta && respuesta.lista !== listaSolicitada) respuesta = null;
        error = limpiarErrorBiblioteca(e, 'No se pudieron cargar los rankings de aitmpl.com.');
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

  function elegirLista(nueva: TipoRanking) {
    if (lista === nueva) return;
    lista = nueva;
    void cargarRanking(false);
  }

  function elegirTipo(nuevo: FiltroTipoRanking) {
    if (tipo === nuevo) return;
    tipo = nuevo;
    void cargarRanking(false);
  }

  function cambiarLimite() {
    void cargarRanking(false);
  }

  function claveElemento(item: ElementoRanking): string {
    return `${item.posicion}-${item.tipo ?? 'otro'}-${item.path}-${item.name}`;
  }

  function estadoEnProyecto(catalogoId: string | null): 'instalado' | 'activo' | 'apagado' | null {
    if (!catalogoId || !contextoInstalacion) return null;
    if (contextoInstalacion.instaladosPorId[catalogoId]) return 'instalado';
    const ref = contextoInstalacion.reforzado?.reforzadosPorId[catalogoId];
    if (ref) return ref.activo ? 'activo' : 'apagado';
    return null;
  }

  const infoListaActiva = $derived(
    listasRanking.find(opcion => opcion.id === lista) ?? listasRanking[0],
  );
  const metadatos = $derived(respuesta ? resumirFuenteFecha(respuesta) : null);
  const tiposVisibles = $derived(
    respuesta ? tiposFiltroRanking(respuesta.tiposDisponibles) : [],
  );
  const resumenExtra = $derived.by(() => {
    if (!respuesta) return '';
    return `${respuesta.items.length.toLocaleString('es-CR')} de ${respuesta.total.toLocaleString('es-CR')} en ${nombreListaRanking(respuesta.lista)} · ${respuesta.tiposDisponibles.length} tipos`;
  });
  const falloSinRed = $derived(error !== '' && esErrorSinConexion(error, sinConexion));

  onMount(() => {
    const actualizarRed = () => {
      sinConexion = typeof navigator !== 'undefined' && navigator.onLine === false;
    };
    actualizarRed();
    window.addEventListener('online', actualizarRed);
    window.addEventListener('offline', actualizarRed);
    void cargarRanking(false);
    return () => {
      ++turnoLista;
      ++turnoDetalle;
      window.removeEventListener('online', actualizarRed);
      window.removeEventListener('offline', actualizarRed);
    };
  });
</script>

<div class="vista-dividida" class:con-detalle={seleccionId !== null}>
  <PaginaQuimera etiqueta="Rankings de la biblioteca">
    <section class="rankings" aria-label="Rankings de la biblioteca">
      <header class="cabecera-seccion">
        <h1>Rankings</h1>
      </header>

      <BannerFuenteRankings
        {metadatos}
        {resumenExtra}
        aviso={respuesta?.aviso ?? ''}
        {cargando}
        {sinConexion}
        etiquetaActualizar="Actualizar rankings"
        alActualizar={() => cargarRanking(true)}
      />

      <div class="filtros-linea">
        <nav class="listas" aria-label="Tipo de ranking">
          {#each listasRanking as opcion (opcion.id)}
            <button
              type="button"
              class="filtro-btn"
              aria-pressed={lista === opcion.id}
              onclick={() => elegirLista(opcion.id)}
            >
              <Icono nombre={iconoListaRanking(opcion.id)} tamano={15} />
              <span>{opcion.nombre}</span>
            </button>
          {/each}
        </nav>

        {#if tiposVisibles.length > 0}
          <select
            id="tipo-ranking"
            aria-label="Filtrar ranking por tipo"
            value={tipo}
            onchange={(e) => elegirTipo(e.currentTarget.value as FiltroTipoRanking)}
          >
            <option value="todos">Todos los tipos</option>
            {#each tiposVisibles as t (t.id)}
              <option value={t.id}>{t.nombre}</option>
            {/each}
          </select>
        {/if}

        <select
          id="limite-ranking"
          aria-label="Mostrar"
          bind:value={limite}
          disabled={cargando}
          onchange={cambiarLimite}
        >
          {#each LIMITES as opcion (opcion)}
            <option value={opcion}>Top {opcion}</option>
          {/each}
        </select>

        <MostrarBloqueadas cantidad={respuesta?.bloqueadas ?? 0} activo={mostrarBloqueadas}
          alCambiar={activo => { mostrarBloqueadas = activo; void cargarRanking(); }} />
      </div>

      {#if error && !respuesta}
        <div class="aviso-error" role="alert">
          <div class="tx">
            <strong><Icono nombre="alerta" tamano={15} /> {falloSinRed ? 'Sin conexión y sin caché local' : 'No se pudieron cargar los rankings'}</strong>
            <span>{error}</span>
          </div>
          <div class="acciones-estado">
            <BotonPagina variante="suave" tamano="fila" onclick={() => cargarRanking(true)}>Reintentar</BotonPagina>
            <BotonPagina variante="lleno" tamano="fila" onclick={alIrAGithub}>Explorar en GitHub</BotonPagina>
          </div>
        </div>
      {:else if error}
        <div class="aviso-error" role="alert">
          <div class="tx">
            <strong><Icono nombre="alerta" tamano={15} /> Error al actualizar el ranking</strong>
            <span>{error}</span>
          </div>
          <BotonPagina variante="suave" tamano="fila" onclick={() => cargarRanking(true)}>Reintentar</BotonPagina>
        </div>
      {/if}

      {#if cargando && !respuesta}
        <div class="silueta-lista" role="status" aria-label="Cargando rankings">
          <i></i><i></i><i></i><i></i><i></i>
        </div>
      {:else if respuesta}
        <div class="barra-estado">
          <p class="nota" aria-live="polite">
            {#if respuesta.items.length === 0}
              Sin elementos disponibles para esta selección.
            {:else}
              {infoListaActiva.nombre} · métrica principal: <strong>{infoListaActiva.metricaPrincipal}</strong>.
            {/if}
          </p>
          {#if cargando}
            <span class="nota" role="status">Actualizando…</span>
          {/if}
        </div>

        <div class="columna-lista">
          {#if respuesta.items.length === 0}
            <VacioPagina frase={`No hay elementos en ${infoListaActiva.nombre}.`}>
              {#snippet accion()}
                {#if tipo !== 'todos'}
                  <BotonPagina variante="suave" tamano="fila" onclick={() => elegirTipo('todos')}>Ver todos los tipos</BotonPagina>
                {:else}
                  <BotonPagina variante="suave" tamano="fila" onclick={() => cargarRanking(true)}>Actualizar</BotonPagina>
                {/if}
              {/snippet}
            </VacioPagina>
          {:else}
            <ol class="lista-plana" bind:this={listaElementos} use:navegarFilas={'button[data-fila]'} aria-busy={cargando}>
              {#each respuesta.items as item (claveElemento(item))}
                <FilaRanking
                  {item}
                  lista={respuesta.lista}
                  activo={seleccionId !== null && seleccionId === item.catalogoId}
                  estadoProyecto={estadoEnProyecto(item.catalogoId)}
                  alAbrirDetalle={abrirDetalle}
                />
              {/each}
            </ol>
          {/if}
        </div>
      {/if}

      <details use:plegable class="como-funciona" bind:open={ayudaAbierta}>
        <summary>
          <span>Cómo funciona</span>
          <IndicadorDespliegue abierto={ayudaAbierta} />
        </summary>
        <p class="como-texto">{infoListaActiva.descripcion}</p>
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
  .vista-dividida { flex: 1; min-height: 0; min-width: 0; display: flex; }
  .panel-inspector { flex: 0 0 clamp(320px, 38%, 480px); min-width: 0; min-height: 0; overflow: auto; background: var(--hoy-fila); }
  .rankings { display: grid; gap: 18px; min-width: 0; color: var(--txt); }
  h1 { margin: 0; font: 700 clamp(28px, 3.8cqi, 42px)/1.05 var(--titulo); letter-spacing: -0.025em; color: var(--hoy-titulo); }
  .filtros-linea { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 10px; padding-bottom: 12px; border-bottom: 1px solid color-mix(in srgb, var(--linea) 65%, transparent); }
  .listas { display: flex; flex-wrap: wrap; gap: 6px; margin-inline-end: auto; }
  .filtro-btn { display: inline-flex; align-items: center; gap: 6px; min-height: 34px; padding: 0 12px; border: 0; border-radius: 17px; background: transparent; color: var(--txt2); font: 500 13px var(--sans); }
  .filtro-btn:hover { background: var(--hoy-suave); color: var(--txt); }
  .filtro-btn[aria-pressed='true'] { background: var(--hoy-suave-hover); color: var(--hoy-titulo); font-weight: 600; }
  .filtro-btn:focus-visible, .filtros-linea select:focus-visible { outline: 2px solid var(--hoy-titulo); outline-offset: 2px; }
  .filtros-linea select { min-height: 34px; padding: 4px 10px; border: 0; border-radius: 17px; background: var(--hoy-suave); color: var(--txt); font: 500 13px var(--sans); }
  .aviso-error { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 10px 16px; padding: 12px 14px; border-radius: 12px; background: var(--hoy-fila); font-size: 14px; }
  .aviso-error .tx { display: grid; gap: 2px; flex: 1 1 16rem; min-width: 0; overflow-wrap: anywhere; }
  .aviso-error strong { display: flex; align-items: center; gap: 6px; color: var(--hoy-rojo-texto); }
  .aviso-error span { color: var(--txt2); font-size: 13px; }
  .acciones-estado { display: flex; flex-wrap: wrap; gap: 8px; }
  .silueta-lista { display: grid; gap: 10px; }
  .silueta-lista i { display: block; height: 54px; border-radius: 12px; background: var(--hoy-suave); }
  .barra-estado { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 16px; }
  .nota { margin: 0; font-size: 13px; color: var(--txt2); }
  .nota strong { color: var(--txt); }
  .columna-lista { display: grid; gap: 12px; min-width: 0; }
  .lista-plana { list-style: none; margin: 0; padding: 0; display: grid; gap: 2px; }
  .como-funciona { padding-top: 12px; border-top: 1px solid color-mix(in srgb, var(--linea) 60%, transparent); font-size: 13px; color: var(--txt2); }
  .como-funciona summary { display: inline-flex; align-items: center; gap: 6px; list-style: none; font-weight: 600; cursor: default; }
  .como-funciona summary::-webkit-details-marker { display: none; }
  .como-texto { margin: 8px 0 0; max-width: 68ch; line-height: 1.5; }
  @container biblioteca (max-width: 820px) { .vista-dividida.con-detalle { flex-direction: column; }
  .panel-inspector { flex: 0 0 auto; max-height: 55vh; }
  }
</style>
