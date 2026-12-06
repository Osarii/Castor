<script lang="ts">
  import MostrarBloqueadas from './MostrarBloqueadas.svelte';
  import PaginaHerramienta from '$lib/ui/pagina/PaginaHerramienta.svelte';
  import TarjetaMetrica from '$lib/ui/pagina/TarjetaMetrica.svelte';
  import ComoFunciona from '$lib/ui/pagina/ComoFunciona.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import InspectorBiblioteca from './InspectorBiblioteca.svelte';
  import { onMount } from 'svelte';
  import Icono from '$lib/ui/Icono.svelte';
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
    if (listaElementos?.closest('.cuerpo')?.contains(document.activeElement)) {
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
    return `${respuesta.items.length.toLocaleString('es-CR')} de ${respuesta.total.toLocaleString('es-CR')} en ${nombreListaRanking(respuesta.lista)}`;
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

<PaginaHerramienta cabeceraLocal titulo="Rankings" ocupado={cargando}>
    {#snippet metricas()}
      <TarjetaMetrica etiqueta="Posiciones devueltas" valor={respuesta?.items.length} />
      <TarjetaMetrica etiqueta="Total de la fuente" valor={respuesta?.total} />
      <TarjetaMetrica etiqueta="Tipos disponibles" valor={respuesta?.tiposDisponibles.length} />
    {/snippet}
<section class="rankings" aria-label="Rankings de la biblioteca">
  <nav class="listas" aria-label="Tipo de ranking">
    {#each listasRanking as opcion (opcion.id)}
      <button
        type="button"
        class="b pestana-ranking"
        aria-pressed={lista === opcion.id}
        onclick={() => elegirLista(opcion.id)}
      >
        <Icono nombre={iconoListaRanking(opcion.id)} />
        <span>{opcion.nombre}</span>
      </button>
    {/each}
  </nav>

  <BannerFuenteRankings
    {metadatos}
    {resumenExtra}
    aviso={respuesta?.aviso ?? ''}
    {cargando}
    {sinConexion}
    etiquetaActualizar="Actualizar rankings"
    alActualizar={() => cargarRanking(true)}
  />

  <div class="barra-filtros">
    <div class="filtros-izq">
      <ComoFunciona><p>{infoListaActiva.descripcion}</p></ComoFunciona>
      {#if tiposVisibles.length > 0}
        <nav class="tipos" aria-label="Filtrar ranking por tipo">
          <button
            type="button"
            class="b chico"
            aria-pressed={tipo === 'todos'}
            onclick={() => elegirTipo('todos')}
          >
            Todos
          </button>
          {#each tiposVisibles as t (t.id)}
            <button
              type="button"
              class="b chico"
              aria-pressed={tipo === t.id}
              onclick={() => elegirTipo(t.id)}
            >
              {t.nombre}
            </button>
          {/each}
        </nav>
      {/if}
    </div>

    <MostrarBloqueadas cantidad={respuesta?.bloqueadas ?? 0} activo={mostrarBloqueadas}
      alCambiar={activo => { mostrarBloqueadas = activo; void cargarRanking(); }} />
    <div class="campo limite">
      <label for="limite-ranking">Mostrar</label>
      <select
        id="limite-ranking"
        bind:value={limite}
        disabled={cargando}
        onchange={cambiarLimite}
      >
        {#each LIMITES as opcion (opcion)}
          <option value={opcion}>Top {opcion}</option>
        {/each}
      </select>
    </div>
  </div>

  {#if error && !respuesta}
    {#if falloSinRed}
      <div class="vacio tarjeta vacio-alerta" role="alert">
        <div class="circ"><Icono nombre="wifi" /></div>
        <strong>Sin conexión y sin caché local</strong>
        <p>{error}</p>
        <div class="acciones-estado">
          <button type="button" class="b chico" onclick={() => cargarRanking(true)}>Reintentar</button>
          <button type="button" class="b chico primario" onclick={alIrAGithub}>Explorar en GitHub</button>
        </div>
      </div>
    {:else}
      <div class="banda" role="alert">
        <Icono nombre="alerta" />
        <div class="tx">
          <strong>No se pudieron cargar los rankings</strong>
          <span>{error}</span>
        </div>
        <div class="acciones-estado">
          <button type="button" class="b chico" onclick={() => cargarRanking(true)}>Reintentar</button>
          <button type="button" class="b chico primario" onclick={alIrAGithub}>Explorar en GitHub</button>
        </div>
      </div>
    {/if}
  {:else if error}
    <div class="banda" role="alert">
      <Icono nombre="alerta" />
      <div class="tx">
        <strong>Error al actualizar el ranking</strong>
        <span>{error}</span>
      </div>
      <button type="button" class="b chico" onclick={() => cargarRanking(true)}>Reintentar</button>
    </div>
  {/if}

  {#if cargando && !respuesta}
    <div class="esqueleto esqueleto-lista" role="status" aria-label="Cargando rankings">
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

    <div class="cuerpo" class:con-detalle={seleccionId !== null}>
      <div class="columna-lista">
        {#if respuesta.items.length === 0}
          <Tarjeta><EstadoVacio icono="onda" titulo="No hay elementos en este ranking" detalle={infoListaActiva.nombre}>
            {#if tipo !== 'todos'}<button class="control-vista" onclick={() => elegirTipo('todos')}>Ver todos los tipos</button>
            {:else}<button class="control-vista" onclick={() => cargarRanking(true)}>Actualizar</button>{/if}
          </EstadoVacio></Tarjeta>
        {:else}
          <ol class="rejilla-biblioteca" bind:this={listaElementos} use:navegarFilas={'button[data-fila]'} aria-busy={cargando}>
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
  .rankings { display: grid; gap: 0.875rem; min-width: 0; color: var(--txt); }
  p { margin: 0; }
  .listas { display: flex; flex-wrap: wrap; gap: 0.45rem; }
  .pestana-ranking {
    background: var(--panel);
    border-color: var(--linea);
    color: var(--txt2);
    font-weight: 550;
  }
  .pestana-ranking:hover:not(:disabled) {
    background: var(--hover);
    border-color: var(--linea2);
    color: var(--txt);
  }
  .barra-filtros { display: flex; flex-wrap: wrap; align-items: end; justify-content: space-between; gap: 0.75rem 1rem; }
  .filtros-izq { display: grid; gap: 0.5rem; min-width: 0; flex: 1 1 20rem; }
  .tipos { display: flex; flex-wrap: wrap; gap: 0.35rem; }
  .limite { min-width: 7.5rem; }
  .limite select { height: 36px; width: 100%; }
  .acciones-estado { display: flex; flex-wrap: wrap; gap: 0.45rem; }
  .barra-estado { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.5rem; }
  .columna-lista { display: grid; gap: 0.75rem; min-width: 0; }
  @container biblioteca (max-width: 520px) {
    .limite { width: 100%; }
  }
</style>
