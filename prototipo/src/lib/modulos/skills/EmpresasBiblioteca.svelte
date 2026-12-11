<script lang="ts">
  import PastillaCategoria from '$lib/ui/PastillaCategoria.svelte';
  import PaginaHerramienta from '$lib/ui/pagina/PaginaHerramienta.svelte';
  import TarjetaMetrica from '$lib/ui/pagina/TarjetaMetrica.svelte';
  import ComoFunciona from '$lib/ui/pagina/ComoFunciona.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import InspectorBiblioteca from './InspectorBiblioteca.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { onMount } from 'svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import BannerFuenteRankings from './BannerFuenteRankings.svelte';
  import DetalleElemento from './DetalleElemento.svelte';
  import DetalleEmpresa from './DetalleEmpresa.svelte';
  import TarjetaEmpresa from './TarjetaEmpresa.svelte';
  import type { DetalleElemento as DetalleElementoDatos } from './catalogoModelo';
  import { limpiarErrorBiblioteca, servicioCatalogo } from './catalogoServicio';
  import {
    filtrarYOrdenarEmpresas,
    filtrosOrigenEmpresa,
    ordenesEmpresa,
    resumirFuenteFecha,
    separarEmpresasPorOrigen,
    type DetalleEmpresa as DetalleEmpresaDatos,
    type FiltroOrigenEmpresa,
    type OrdenEmpresas,
    type RespuestaEmpresas,
    type ResumenEmpresa,
  } from './rankingsModelo';
  import { servicioRankings } from './rankingsServicio';
  import { esErrorSinConexion } from './rankingsUi';
  import type { ContextoInstalacionUi } from './instalacionModelo';
  let {
    alIrAGithub,
    contextoInstalacion,
  }: {
    alIrAGithub: () => void;
    contextoInstalacion?: ContextoInstalacionUi;
  } = $props();
  let respuesta = $state<RespuestaEmpresas | null>(null);
  let origen = $state<FiltroOrigenEmpresa>('todas');
  let orden = $state<OrdenEmpresas>('instalaciones');
  let texto = $state('');

  let cargando = $state(false);
  let error = $state('');
  let sinConexion = $state(false);

  let origenFicha: HTMLButtonElement | undefined;
  let teclado = $state(true);
  let empresaSlug = $state<string | null>(null);
  let detalleEmpresa = $state<DetalleEmpresaDatos | null>(null);
  let cargandoEmpresa = $state(false);
  let errorEmpresa = $state('');

  let elementoId = $state<string | null>(null);
  let detalleElemento = $state<DetalleElementoDatos | null>(null);
  let cargandoElemento = $state(false);
  let errorElemento = $state('');

  let turnoEmpresas = 0;
  let turnoDetalleEmpresa = 0;
  let turnoDetalleElemento = 0;

  async function cargarEmpresas(forzar = false) {
    const actual = ++turnoEmpresas;
    cargando = true;
    error = '';
    try {
      const datos = await servicioRankings().consultarEmpresas(
        { origen: 'todas', orden: 'instalaciones' },
        forzar,
      );
      if (actual === turnoEmpresas) respuesta = datos;
    } catch (e) {
      if (actual === turnoEmpresas) {
        error = limpiarErrorBiblioteca(e, 'No se pudo cargar el directorio de empresas de aitmpl.com.');
      }
    } finally {
      if (actual === turnoEmpresas) cargando = false;
    }
  }

  let mostrarBloqueadas = $state(false);

  async function abrirEmpresa(slug: string, forzar = false) {
    if (slug !== empresaSlug) mostrarBloqueadas = false;
    cerrarElemento();
    empresaSlug = slug;
    const actual = ++turnoDetalleEmpresa;
    cargandoEmpresa = true;
    errorEmpresa = '';
    if (!forzar && detalleEmpresa?.empresa.slug !== slug) {
      detalleEmpresa = null;
    }
    try {
      const datos = await servicioRankings().obtenerDetalleEmpresa(slug, {
        forzar,
        cargarCatalogo: true,
        mostrarBloqueadas,
      });
      if (actual === turnoDetalleEmpresa) detalleEmpresa = datos;
    } catch (e) {
      if (actual === turnoDetalleEmpresa) {
        detalleEmpresa = null;
        errorEmpresa = limpiarErrorBiblioteca(e, 'No se pudo cargar el detalle de la empresa.');
      }
    } finally {
      if (actual === turnoDetalleEmpresa) cargandoEmpresa = false;
    }
  }

  function cerrarEmpresa() {
    ++turnoDetalleEmpresa;
    empresaSlug = null;
    detalleEmpresa = null;
    errorEmpresa = '';
    cargandoEmpresa = false;
    cerrarElemento();
    origenFicha?.focus();
  }

  async function abrirElemento(id: string) {
    elementoId = id;
    const actual = ++turnoDetalleElemento;
    cargandoElemento = true;
    errorElemento = '';
    try {
      const datos = await servicioCatalogo().obtenerDetalle(id);
      if (actual === turnoDetalleElemento) detalleElemento = datos;
    } catch (e) {
      if (actual === turnoDetalleElemento) {
        detalleElemento = null;
        errorElemento = limpiarErrorBiblioteca(e, 'No se pudo cargar el detalle del componente.');
      }
    } finally {
      if (actual === turnoDetalleElemento) cargandoElemento = false;
    }
  }

  function cerrarElemento() {
    ++turnoDetalleElemento;
    elementoId = null;
    detalleElemento = null;
    errorElemento = '';
    cargandoElemento = false;
  }

  function limpiarFiltros() {
    origen = 'todas';
    texto = '';
  }

  function cuentaOrigen(id: FiltroOrigenEmpresa): number | null {
    if (!respuesta) return null;
    if (id === 'oficial') return respuesta.totalOficiales;
    if (id === 'comunidad') return respuesta.totalComunidad;
    return respuesta.totalEmpresas;
  }

  const metadatos = $derived(respuesta ? resumirFuenteFecha(respuesta) : null);
  const filtradas = $derived(
    respuesta ? filtrarYOrdenarEmpresas(respuesta.items, { origen, texto, orden }) : [],
  );
  const agrupadas = $derived(separarEmpresasPorOrigen(filtradas));
  const mostrarPorSecciones = $derived(
    origen === 'todas' &&
      orden === 'instalaciones' &&
      texto.trim() === '' &&
      agrupadas.oficiales.length > 0 &&
      agrupadas.comunidad.length > 0,
  );
  const falloSinRed = $derived(error !== '' && esErrorSinConexion(error, sinConexion));

  onMount(() => {
    const actualizarRed = () => {
      sinConexion = typeof navigator !== 'undefined' && navigator.onLine === false;
    };
    actualizarRed();
    window.addEventListener('online', actualizarRed);
    window.addEventListener('offline', actualizarRed);
    void cargarEmpresas(false);
    return () => {
      ++turnoEmpresas;
      ++turnoDetalleEmpresa;
      ++turnoDetalleElemento;
      window.removeEventListener('online', actualizarRed);
      window.removeEventListener('offline', actualizarRed);
    };
  });
</script>

{#snippet listaEmpresas(items: ResumenEmpresa[])}
  <ul class="rejilla-biblioteca" aria-busy={cargando} use:navegarFilas>
    {#each items as emp (emp.slug)}
      <TarjetaEmpresa
        empresa={emp}
        actualizadoEn={respuesta?.actualizadoEn ?? 0}
        activa={empresaSlug === emp.slug}
        alSeleccionar={(slug, e) => {
          origenFicha = e.currentTarget as HTMLButtonElement;
          teclado = e.detail === 0;
          void abrirEmpresa(slug);
        }}
      />
    {/each}
  </ul>
{/snippet}

<PaginaHerramienta cabeceraLocal titulo="Por empresa" ocupado={cargando}>
    {#snippet metricas()}
      <TarjetaMetrica etiqueta="Empresas" valor={respuesta?.totalEmpresas} />
      <TarjetaMetrica etiqueta="Con colección oficial" valor={respuesta?.totalOficiales} />
      <TarjetaMetrica etiqueta="Con colección comunitaria" valor={respuesta?.totalComunidad} />
      <TarjetaMetrica etiqueta="Coincidencias" valor={respuesta ? filtradas.length : null} />
    {/snippet}
<section class="empresas" aria-label="Colecciones por empresa">
  <BannerFuenteRankings
    {metadatos}
    aviso={respuesta?.aviso ?? ''}
    {cargando}
    {sinConexion}
    etiquetaActualizar="Actualizar empresas"
    alActualizar={() => cargarEmpresas(true)}
  />
  <ComoFunciona><p>Las colecciones oficiales y comunitarias pueden pertenecer a una misma empresa.</p></ComoFunciona>
  <nav class="origenes" aria-label="Filtrar empresas por origen">
    {#each filtrosOrigenEmpresa as filtro (filtro.id)}
      {@const total = cuentaOrigen(filtro.id)}
      <button
        type="button"
        class="b chico"
        aria-pressed={origen === filtro.id}
        onclick={() => { origen = filtro.id; }}
      >
        {filtro.nombre}
        {#if total !== null}
          <span class="cuenta mono">{total.toLocaleString('es-CR')}</span>
        {/if}
      </button>
    {/each}
  </nav>
  <div class="controles">
    <div class="campo">
      <label for="busqueda-empresas">Buscar empresa</label>
      <div class="entrada">
        <Icono nombre="buscar" />
        <input
          id="busqueda-empresas"
          type="search"
          bind:value={texto}
          maxlength="80"
          placeholder="Nombre, identificador o descripción"
        />
        {#if texto}
          <button type="button" onclick={() => { texto = ''; }} aria-label="Limpiar búsqueda de empresas">
            <Icono nombre="cerrar" />
          </button>
        {/if}
      </div>
    </div>
    <div class="campo">
      <label for="orden-empresas">Ordenar por</label>
      <select id="orden-empresas" bind:value={orden} disabled={!respuesta}>
        {#each ordenesEmpresa as opcion (opcion.id)}
          <option value={opcion.id}>{opcion.nombre}</option>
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
          <button type="button" class="b chico" onclick={() => cargarEmpresas(true)}>Reintentar</button>
          <button type="button" class="b chico primario" onclick={alIrAGithub}>Explorar en GitHub</button>
        </div>
      </div>
    {:else}
      <div class="banda" role="alert">
        <Icono nombre="alerta" />
        <div class="tx">
          <strong>No se pudo cargar el listado por empresa</strong>
          <span>{error}</span>
        </div>
        <div class="acciones-estado">
          <button type="button" class="b chico" onclick={() => cargarEmpresas(true)}>Reintentar</button>
          <button type="button" class="b chico primario" onclick={alIrAGithub}>Explorar en GitHub</button>
        </div>
      </div>
    {/if}
  {:else if error}
    <div class="banda" role="alert">
      <Icono nombre="alerta" />
      <div class="tx">
        <strong>Error al actualizar empresas</strong>
        <span>{error}</span>
      </div>
      <button type="button" class="b chico" onclick={() => cargarEmpresas(true)}>Reintentar</button>
    </div>
  {/if}
  {#if cargando && !respuesta}
    <div class="esqueleto esqueleto-tarjetas" role="status" aria-label="Cargando empresas">
      <i></i><i></i><i></i><i></i>
    </div>
  {:else if respuesta}
    <div class="barra-estado">
      <p class="nota" aria-live="polite">
        {#if filtradas.length === 0}
          Sin empresas para los filtros actuales.
        {:else}
          Mostrando {filtradas.length.toLocaleString('es-CR')} de {respuesta.totalEmpresas.toLocaleString('es-CR')} empresas.
          Se distingue el contenido oficial del de la comunidad. Una empresa puede incluir ambos.
        {/if}
      </p>
      {#if cargando}
        <span class="nota" role="status">Actualizando…</span>
      {/if}
    </div>

    <div class="cuerpo" class:con-detalle={empresaSlug !== null}>
      <div class="columna-lista">
        {#if respuesta.items.length === 0}
          <Tarjeta><EstadoVacio icono="maletin" titulo="No hay empresas disponibles">
            <button class="control-vista" onclick={() => cargarEmpresas(true)}>Actualizar</button>
          </EstadoVacio></Tarjeta>
        {:else if filtradas.length === 0}
          <Tarjeta><EstadoVacio icono="buscar" titulo="No hay empresas que coincidan"
            detalle="Cambia el texto de búsqueda o el filtro de origen.">
            <button class="control-vista" onclick={limpiarFiltros}>Limpiar filtros</button>
          </EstadoVacio></Tarjeta>
        {:else if mostrarPorSecciones}
          <div class="grupo-empresas">
            <div class="grupo-cabecera">
              <h3>Con contenido oficial</h3>
              <span class="pil trabajando">{agrupadas.oficiales.length}</span>
            </div>
            {@render listaEmpresas(agrupadas.oficiales)}
          </div>

          <div class="grupo-empresas">
            <div class="grupo-cabecera">
              <h3>Mantenidas por la comunidad</h3>
              <PastillaCategoria texto={agrupadas.comunidad.length} />
            </div>
            {@render listaEmpresas(agrupadas.comunidad)}
          </div>
        {:else}
          {@render listaEmpresas(filtradas)}
        {/if}
      </div>

      {#if empresaSlug !== null}
        {#key empresaSlug}
        <InspectorBiblioteca {teclado} enfocar={teclado} alCerrar={elementoId ? cerrarElemento : cerrarEmpresa}>
        {#if elementoId !== null}
          <div class="panel-elemento">
            <button type="button" class="b chico fantasma volver" onclick={cerrarElemento}>
              <Icono nombre="atras" />
              Volver a {detalleEmpresa?.empresa.name ?? 'la empresa'}
            </button>
            <DetalleElemento
              detalle={detalleElemento}
              cargandoDetalle={cargandoElemento}
              errorDetalle={errorElemento}
              {contextoInstalacion}
              alCerrar={cerrarElemento}
              alReintentarDetalle={() => { if (elementoId) void abrirElemento(elementoId); }}
            />
          </div>
        {:else}
          <DetalleEmpresa
            detalle={detalleEmpresa}
            cargando={cargandoEmpresa}
            error={errorEmpresa}
            elementoActivoId={elementoId}
            {contextoInstalacion}
            alCerrar={cerrarEmpresa}
            alReintentar={() => { if (empresaSlug) void abrirEmpresa(empresaSlug, true); }}
            {mostrarBloqueadas} alCambiarBloqueadas={activo => { mostrarBloqueadas = activo; if (empresaSlug) void abrirEmpresa(empresaSlug); }}
            alSeleccionarComponente={abrirElemento}
          />
        {/if}
        </InspectorBiblioteca>
        {/key}
      {/if}
    </div>
  {/if}
</section>
</PaginaHerramienta>

<style>
  .empresas { display: grid; gap: 0.875rem; min-width: 0; color: var(--txt); } h3, p { margin: 0; } .origenes { display: flex; flex-wrap: wrap; gap: 0.4rem; } .controles { display: grid; grid-template-columns: minmax(14rem, 1.8fr) minmax(11rem, 1fr); gap: 0.65rem; align-items: end; } .controles select { height: 36px; width: 100%; } .acciones-estado { display: flex; flex-wrap: wrap; gap: 0.45rem; } .barra-estado { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.5rem; } .columna-lista { display: grid; gap: 1rem; min-width: 0; } .grupo-empresas { display: grid; gap: 0.55rem; min-width: 0; } .grupo-cabecera { display: flex; align-items: center; gap: 0.5rem; } .grupo-cabecera h3 { font-size: var(--f-vista); font-weight: 650; } .panel-elemento { display: grid; gap: 0.5rem; min-width: 0; }
  .volver { justify-self: start; } @container biblioteca (max-width: 600px) { .controles { grid-template-columns: minmax(0, 1fr); } } @media (max-width: 600px) { .controles { grid-template-columns: minmax(0, 1fr); } }
</style>
