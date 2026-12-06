<script lang="ts">
  import { onMount, untrack } from 'svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import AvisoCopiaBiblioteca from './AvisoCopiaBiblioteca.svelte';
  import type { OrigenCopia, RevisionCopia } from './seguridadBibliotecaModelo';
  import PaginaHerramienta from '$lib/ui/pagina/PaginaHerramienta.svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import TarjetaMetrica from '$lib/ui/pagina/TarjetaMetrica.svelte';
  import ComoFunciona from '$lib/ui/pagina/ComoFunciona.svelte';
  import { limpiarErrorBiblioteca, servicioCatalogo } from './catalogoServicio';
  import { formatearFechaCortaUnix, type DetalleElemento as DatosDetalle } from './catalogoModelo';
  import DetalleElemento from './DetalleElemento.svelte';
  import FilaRanking from './FilaRanking.svelte';
  import InspectorBiblioteca from './InspectorBiblioteca.svelte';
  import type { ContextoInstalacionUi, ElementoInstalado } from './instalacionModelo';
  import { servicioInstalacion } from './instalacionServicio';
  import type { RespuestaRanking } from './rankingsModelo';
  import { servicioRankings } from './rankingsServicio';
  import type { EstadoUsoAgentes } from './usoAgentesModelo';

  let { enTauri, instaladas, reforzados, locales, errorInventario, alReintentarInventario, alCatalogo, alRankings, contexto,
    recientes, alVerInstalado, bloqueadas, desinstalando, alDesinstalar }: {
    enTauri: boolean; instaladas?: number; reforzados?: number; locales?: number; errorInventario: string;
    alReintentarInventario: () => void; alCatalogo: (e: MouseEvent) => void; alRankings: (e: MouseEvent) => void;
    bloqueadas: { copia: RevisionCopia; origen: OrigenCopia }[];
    desinstalando: boolean;
    alDesinstalar: (origen: OrigenCopia, id: string) => void;
    contexto: ContextoInstalacionUi; recientes: ElementoInstalado[]; alVerInstalado: (id: string) => void;
  } = $props();

  let ranking = $state<RespuestaRanking>();
  let errorRanking = $state('');
  let cargando = $state(false);
  let uso = $state<EstadoUsoAgentes>();
  let errorUso = $state('');
  let seleccionado = $state('');
  let detalle = $state<DatosDetalle | null>(null);
  let errorDetalle = $state('');
  let cargandoDetalle = $state(false);
  let origen = $state<HTMLButtonElement>();
  let teclado = $state(true);
  let turno = 0;
  let turnoUso = 0;

  async function cargarRanking(forzar = false) {
    cargando = true;
    errorRanking = '';
    try {
      ranking = await servicioRankings().consultarRanking({ lista: 'instalados', limite: 6 }, forzar);
    } catch (e) {
      errorRanking = limpiarErrorBiblioteca(e, 'No se pudo cargar el ranking.');
    } finally {
      cargando = false;
    }
  }
  onMount(() => { if (enTauri) void cargarRanking(); });

  async function cargarUso(id: string) {
    const actual = ++turnoUso;
    errorUso = '';
    try {
      const datos = await servicioInstalacion().obtenerEstadoUsoAgentes(id);
      if (actual === turnoUso && contexto.proyecto?.id === id) uso = datos;
    } catch (e) {
      if (actual === turnoUso && contexto.proyecto?.id === id) {
        errorUso = limpiarErrorBiblioteca(e, 'No se pudo consultar el uso en agentes.');
      }
    }
  }
  $effect(() => {
    const id = contexto.proyecto?.id;
    // Los cambios de inventario pueden modificar el contexto aportado al agente.
    const instalados = contexto.instaladosPorId;
    const activos = contexto.reforzado?.reforzadosPorId;
    void instalados; void activos; void locales;
    untrack(() => {
      uso = undefined;
      errorUso = '';
      ++turnoUso;
      if (enTauri && id) void cargarUso(id);
    });
  });

  async function abrir(id: string, evento?: MouseEvent) {
    if (evento?.currentTarget instanceof HTMLButtonElement) {
      origen = evento.currentTarget;
      teclado = evento.detail === 0;
    }
    seleccionado = id;
    detalle = null;
    errorDetalle = '';
    cargandoDetalle = true;
    const actual = ++turno;
    try {
      const datos = await servicioCatalogo().obtenerDetalle(id);
      if (actual === turno) detalle = datos;
    } catch (e) {
      if (actual === turno) errorDetalle = limpiarErrorBiblioteca(e, 'No se pudo cargar la ficha.');
    } finally {
      if (actual === turno) cargandoDetalle = false;
    }
  }

  function cerrar() {
    ++turno;
    seleccionado = '';
    origen?.focus();
  }
</script>

<PaginaHerramienta ocupado={cargando}>
  {#snippet metricas()}
    <TarjetaMetrica etiqueta="Instaladas" valor={instaladas} detalle={contexto.proyecto?.nombre} />
    <TarjetaMetrica etiqueta="MCPs y plugins" valor={reforzados} detalle={contexto.proyecto?.nombre} />
    <TarjetaMetrica etiqueta="Locales detectadas" valor={locales} />
    {#if uso}<TarjetaMetrica etiqueta="Aportes activos" valor={uso.totalActivos} detalle={`${uso.totalArchivosAportados} archivos de contexto`} />{/if}
  {/snippet}
  {#snippet tarjetaEstado()}
    {#if errorInventario}
      <Tarjeta><EstadoVacio tipo="error" titulo="Inventario sin actualizar" detalle={errorInventario}>
        <button class="control-vista" onclick={alReintentarInventario}>Reintentar</button>
      </EstadoVacio></Tarjeta>
    {/if}
  {/snippet}
  {#if bloqueadas.length}
    <Tarjeta titulo="Copias que requieren atención">
      <div class="avisos-seguridad">
        {#each bloqueadas as { copia, origen } (`${origen}:${copia.id}`)}
          <AvisoCopiaBiblioteca {copia} {desinstalando} enPortada alDesinstalar={() => alDesinstalar(origen, copia.id)} />
        {/each}
      </div>
    </Tarjeta>
  {/if}
  <div class="cuerpo" class:con-detalle={!!seleccionado}>
    <Tarjeta titulo="Más instaladas">
      {#if ranking?.items.length}
        <ol class="rejilla-biblioteca" use:navegarFilas={'button[data-fila]'}>
          {#each ranking.items as item (`${item.posicion}:${item.path}:${item.name}`)}
            <FilaRanking {item} lista={ranking.lista} activo={seleccionado === item.catalogoId} alAbrirDetalle={abrir} />
          {/each}
        </ol>
        {#if errorRanking}<p class="nota" role="alert">{errorRanking} · Sin actualizar</p>{/if}
        <button class="control-vista enlace" onclick={alRankings}>Ver rankings</button>
      {:else}
        <EstadoVacio icono="onda" tipo={cargando ? 'cargando' : errorRanking ? 'error' : 'vacio'}
          titulo={cargando ? 'Cargando ranking…' : 'Sin resultados del ranking'} detalle={errorRanking || undefined}>
          {#if !cargando}
            {#if enTauri}<button class="control-vista" onclick={() => cargarRanking(true)}>Actualizar ranking</button>
            {:else}<button class="control-vista" onclick={alCatalogo}>Abrir catálogo</button>{/if}
          {/if}
        </EstadoVacio>
      {/if}
    </Tarjeta>
    {#if seleccionado}
      {#key seleccionado}
        <InspectorBiblioteca {teclado} enfocar={teclado} alCerrar={cerrar}>
          <DetalleElemento {detalle} {cargandoDetalle} {errorDetalle} contextoInstalacion={contexto}
            alCerrar={cerrar} alReintentarDetalle={() => abrir(seleccionado)} />
        </InspectorBiblioteca>
      {/key}
    {/if}
  </div>
  {#if recientes.length}
    <Tarjeta titulo="Instalaciones recientes">
      <ul class="recientes" use:navegarFilas>
        {#each recientes as item (item.id)}
          <li><button class="fila-escritorio" data-fila onclick={() => alVerInstalado(item.id)}>
            <strong class="fila-principal">{item.name}</strong>
            <small>{formatearFechaCortaUnix(item.actualizadoEn)}</small>
          </button></li>
        {/each}
      </ul>
    </Tarjeta>
  {/if}
  <ComoFunciona>
    <p>El ranking muestra instalaciones registradas por su fuente. El inventario de arriba se lee del equipo y del proyecto seleccionado.</p>
    {#if uso}
      <ul class="agentes">
        {#each uso.agentesSoportados as agente (agente.id)}
          <li><strong>{agente.nombre}</strong><span>{agente.notaReal || agente.entrega}</span></li>
        {/each}
      </ul>
    {:else if errorUso && contexto.proyecto}
      <p role="alert">{errorUso}</p>
      <button class="control-vista enlace" onclick={() => { if (contexto.proyecto) void cargarUso(contexto.proyecto.id); }}>Reintentar uso en agentes</button>
    {/if}
  </ComoFunciona>
</PaginaHerramienta>

<style>
  .avisos-seguridad { display: grid; gap: 6px; }
  p { margin:0; }
  .enlace { justify-self:start; }
  .agentes { display:grid; gap:6px; margin:0; padding:0; list-style:none; }
  .agentes li { display:flex; flex-wrap:wrap; gap:4px 10px; }
  .recientes { list-style:none; margin:0; padding:0; }
</style>
