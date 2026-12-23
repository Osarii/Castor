<script lang="ts">
  import { plegable } from '$lib/ui/transicion';
  import { onMount } from 'svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import IndicadorDespliegue from '$lib/ui/pagina/IndicadorDespliegue.svelte';
  import PaginaQuimera from '$lib/ui/pagina/PaginaQuimera.svelte';
  import SeccionPagina from '$lib/ui/pagina/SeccionPagina.svelte';
  import VacioPagina from '$lib/ui/pagina/VacioPagina.svelte';
  import InspectorBiblioteca from './InspectorBiblioteca.svelte';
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

  let mostrarBloqueadas = $state(false);
  let ayudaAbierta = $state(false);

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
  const resumenExtra = $derived(
    respuesta
      ? `${respuesta.totalEmpresas.toLocaleString('es-CR')} empresas · ${respuesta.totalOficiales.toLocaleString('es-CR')} oficiales · ${respuesta.totalComunidad.toLocaleString('es-CR')} comunitarias · ${filtradas.length.toLocaleString('es-CR')} coincidencias`
      : '',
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
  <ul class="lista-plana" aria-busy={cargando} use:navegarFilas>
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

<div class="vista-dividida" class:con-detalle={empresaSlug !== null}>
  <PaginaQuimera etiqueta="Colecciones por empresa">
    <section class="empresas" aria-label="Colecciones por empresa">
      <header class="cabecera-seccion">
        <h1>Por empresa</h1>
      </header>

      <BannerFuenteRankings
        {metadatos}
        {resumenExtra}
        aviso={respuesta?.aviso ?? ''}
        {cargando}
        {sinConexion}
        etiquetaActualizar="Actualizar empresas"
        alActualizar={() => cargarEmpresas(true)}
      />

      <div class="filtros-linea">
        <div class="buscador">
          <Icono nombre="buscar" tamano={16} />
          <input
            id="busqueda-empresas"
            type="search"
            aria-label="Buscar empresa"
            bind:value={texto}
            maxlength="80"
            placeholder="Nombre, identificador o descripción"
          />
          {#if texto}
            <button type="button" class="limpiar-btn" onclick={() => { texto = ''; }} aria-label="Limpiar búsqueda de empresas">
              <Icono nombre="cerrar" tamano={14} />
            </button>
          {/if}
        </div>

        <nav class="origenes" aria-label="Filtrar empresas por origen">
          {#each filtrosOrigenEmpresa as filtro (filtro.id)}
            {@const total = cuentaOrigen(filtro.id)}
            <button
              type="button"
              class="filtro-btn"
              aria-pressed={origen === filtro.id}
              onclick={() => { origen = filtro.id; }}
            >
              {filtro.nombre}{#if total !== null} · {total.toLocaleString('es-CR')}{/if}
            </button>
          {/each}
        </nav>

        <select id="orden-empresas" aria-label="Ordenar por" bind:value={orden} disabled={!respuesta}>
          {#each ordenesEmpresa as opcion (opcion.id)}
            <option value={opcion.id}>{opcion.nombre}</option>
          {/each}
        </select>
      </div>

      {#if error && !respuesta}
        <div class="aviso-error" role="alert">
          <div class="tx">
            <strong><Icono nombre="alerta" tamano={15} /> {falloSinRed ? 'Sin conexión y sin caché local' : 'No se pudo cargar el listado por empresa'}</strong>
            <span>{error}</span>
          </div>
          <div class="acciones-estado">
            <BotonPagina variante="suave" tamano="fila" onclick={() => cargarEmpresas(true)}>Reintentar</BotonPagina>
            <BotonPagina variante="lleno" tamano="fila" onclick={alIrAGithub}>Explorar en GitHub</BotonPagina>
          </div>
        </div>
      {:else if error}
        <div class="aviso-error" role="alert">
          <div class="tx">
            <strong><Icono nombre="alerta" tamano={15} /> Error al actualizar empresas</strong>
            <span>{error}</span>
          </div>
          <BotonPagina variante="suave" tamano="fila" onclick={() => cargarEmpresas(true)}>Reintentar</BotonPagina>
        </div>
      {/if}

      {#if cargando && !respuesta}
        <div class="silueta-lista" role="status" aria-label="Cargando empresas">
          <i></i><i></i><i></i><i></i>
        </div>
      {:else if respuesta}
        <div class="barra-estado">
          <p class="nota" aria-live="polite">
            {#if filtradas.length === 0}
              Sin empresas para los filtros actuales.
            {:else}
              Mostrando {filtradas.length.toLocaleString('es-CR')} de {respuesta.totalEmpresas.toLocaleString('es-CR')} empresas.
            {/if}
          </p>
          {#if cargando}
            <span class="nota" role="status">Actualizando…</span>
          {/if}
        </div>

        <div class="columna-lista">
          {#if respuesta.items.length === 0}
            <VacioPagina frase="No hay empresas disponibles.">
              {#snippet accion()}<BotonPagina variante="suave" tamano="fila" onclick={() => cargarEmpresas(true)}>Actualizar</BotonPagina>{/snippet}
            </VacioPagina>
          {:else if filtradas.length === 0}
            <VacioPagina frase="No hay empresas que coincidan con el texto o el filtro de origen.">
              {#snippet accion()}<BotonPagina variante="suave" tamano="fila" onclick={limpiarFiltros}>Limpiar filtros</BotonPagina>{/snippet}
            </VacioPagina>
          {:else if mostrarPorSecciones}
            <SeccionPagina titulo="Con contenido oficial" cuenta={agrupadas.oficiales.length}>
              {@render listaEmpresas(agrupadas.oficiales)}
            </SeccionPagina>
            <SeccionPagina titulo="Mantenidas por la comunidad" cuenta={agrupadas.comunidad.length}>
              {@render listaEmpresas(agrupadas.comunidad)}
            </SeccionPagina>
          {:else}
            {@render listaEmpresas(filtradas)}
          {/if}
        </div>
      {/if}

      <details use:plegable class="como-funciona" bind:open={ayudaAbierta}>
        <summary>
          <span>Cómo funciona</span>
          <IndicadorDespliegue abierto={ayudaAbierta} />
        </summary>
        <p class="como-texto">Las colecciones oficiales y comunitarias pueden pertenecer a una misma empresa. Se distingue el contenido oficial del de la comunidad.</p>
      </details>
    </section>
  </PaginaQuimera>

  {#if empresaSlug !== null}
    <div class="panel-inspector">
      {#key empresaSlug}
        <InspectorBiblioteca {teclado} enfocar={teclado} alCerrar={elementoId ? cerrarElemento : cerrarEmpresa}>
          {#if elementoId !== null}
            <div class="panel-elemento">
              <div class="volver-barra">
                <BotonPagina variante="discreto" tamano="fila" onclick={cerrarElemento}>
                  <Icono nombre="atras" tamano={15} />
                  Volver a {detalleEmpresa?.empresa.name ?? 'la empresa'}
                </BotonPagina>
              </div>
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
              {mostrarBloqueadas}
              alCambiarBloqueadas={activo => { mostrarBloqueadas = activo; if (empresaSlug) void abrirEmpresa(empresaSlug); }}
              alSeleccionarComponente={abrirElemento}
            />
          {/if}
        </InspectorBiblioteca>
      {/key}
    </div>
  {/if}
</div>

<style>
  .vista-dividida { flex: 1; min-height: 0; min-width: 0; display: flex; } .panel-inspector { flex: 0 0 clamp(320px, 38%, 480px); min-width: 0; min-height: 0; overflow: auto; background: var(--hoy-fila); } .empresas { display: grid; gap: 18px; min-width: 0; color: var(--txt); } h1 { margin: 0; font: 700 clamp(28px, 3.8cqi, 42px)/1.05 var(--titulo); letter-spacing: -0.025em; color: var(--hoy-titulo); } .filtros-linea { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 10px; padding-bottom: 12px; border-bottom: 1px solid color-mix(in srgb, var(--linea) 65%, transparent); } .buscador { display: inline-flex; align-items: center; gap: 8px; flex: 1 1 15rem; min-width: 0; min-height: 34px; padding: 0 12px; border-radius: 17px; background: var(--hoy-suave); color: var(--txt2); } .buscador input { flex: 1; min-width: 0; padding: 6px 0; border: 0; background: transparent; color: var(--txt); font: 400 14px var(--sans); } .buscador input:focus-visible { outline: none; } .buscador:focus-within { outline: 2px solid var(--hoy-titulo); outline-offset: 2px; } .limpiar-btn { display: inline-grid; place-items: center; padding: 4px; border: 0; border-radius: 50%; background: transparent; color: var(--txt2); } .limpiar-btn:hover { background: var(--hoy-suave-hover); color: var(--txt); } .origenes { display: flex; flex-wrap: wrap; gap: 4px; } .filtro-btn { min-height: 34px; padding: 0 12px; border: 0; border-radius: 17px; background: transparent; color: var(--txt2); font: 500 13px var(--sans); } .filtro-btn:hover { background: var(--hoy-suave); color: var(--txt); } .filtro-btn[aria-pressed='true'] { background: var(--hoy-suave-hover); color: var(--hoy-titulo); font-weight: 600; } .filtro-btn:focus-visible, .filtros-linea select:focus-visible { outline: 2px solid var(--hoy-titulo); outline-offset: 2px; } .filtros-linea select { min-height: 34px; padding: 4px 10px; border: 0; border-radius: 17px; background: var(--hoy-suave); color: var(--txt); font: 500 13px var(--sans); } .aviso-error { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 10px 16px; padding: 12px 14px; border-radius: 12px; background: var(--hoy-fila); font-size: 14px; } .aviso-error .tx { display: grid; gap: 2px; flex: 1 1 16rem; min-width: 0; overflow-wrap: anywhere; } .aviso-error strong { display: flex; align-items: center; gap: 6px; color: var(--hoy-rojo-texto); } .aviso-error span { color: var(--txt2); font-size: 13px; } .acciones-estado { display: flex; flex-wrap: wrap; gap: 8px; } .silueta-lista { display: grid; gap: 10px; } .silueta-lista i { display: block; height: 54px; border-radius: 12px; background: var(--hoy-suave); } .barra-estado { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 16px; } .nota { margin: 0; font-size: 13px; color: var(--txt2); } .columna-lista { display: grid; gap: 24px; min-width: 0; } .lista-plana { list-style: none; margin: 0; padding: 0; display: grid; gap: 2px; } .panel-elemento { display: grid; gap: 4px; min-width: 0; } .volver-barra { padding: 12px 18px 0; } .como-funciona { padding-top: 12px; border-top: 1px solid color-mix(in srgb, var(--linea) 60%, transparent); font-size: 13px; color: var(--txt2); } .como-funciona summary { display: inline-flex; align-items: center; gap: 6px; list-style: none; font-weight: 600; cursor: default; } .como-funciona summary::-webkit-details-marker { display: none; } .como-texto { margin: 8px 0 0; max-width: 68ch; line-height: 1.5; }
  @container biblioteca (max-width: 820px) { .vista-dividida.con-detalle { flex-direction: column; } .panel-inspector { flex: 0 0 auto; max-height: 55vh; } }
</style>
