<script lang="ts">
  import { plegable } from '$lib/ui/transicion';
  import { onMount, untrack } from 'svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import FilaPagina from '$lib/ui/pagina/FilaPagina.svelte';
  import FocoPagina from '$lib/ui/pagina/FocoPagina.svelte';
  import IndicadorDespliegue from '$lib/ui/pagina/IndicadorDespliegue.svelte';
  import PaginaQuimera from '$lib/ui/pagina/PaginaQuimera.svelte';
  import SeccionPagina from '$lib/ui/pagina/SeccionPagina.svelte';
  import VacioPagina from '$lib/ui/pagina/VacioPagina.svelte';
  import AvisoCopiaBiblioteca from './AvisoCopiaBiblioteca.svelte';
  import type { OrigenCopia, RevisionCopia } from './seguridadBibliotecaModelo';
  import { limpiarErrorBiblioteca, servicioCatalogo } from './catalogoServicio';
  import { formatearFechaCortaUnix, nombreTipoSingular, type DetalleElemento as DatosDetalle } from './catalogoModelo';
  import DetalleElemento from './DetalleElemento.svelte';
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
  let ayudaAbierta = $state(false);
  let turno = 0;
  let turnoUso = 0;

  const destacado = $derived(ranking?.items[0] ?? null);
  const primeraBloqueada = $derived(bloqueadas[0] ?? null);

  const resumenLinea = $derived.by(() => {
    const partes: string[] = [];
    if (instaladas !== undefined) partes.push(`${instaladas.toLocaleString('es-CR')} ${instaladas === 1 ? 'instalada' : 'instaladas'}`);
    if (reforzados !== undefined) partes.push(`${reforzados.toLocaleString('es-CR')} MCPs y plugins`);
    if (locales !== undefined) partes.push(`${locales.toLocaleString('es-CR')} locales`);
    if (uso) partes.push(`${uso.totalActivos.toLocaleString('es-CR')} aportes activos (${uso.totalArchivosAportados.toLocaleString('es-CR')} archivos de contexto)`);
    return partes.join(' · ');
  });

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
    } else {
      teclado = true;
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

{#snippet foco()}
  {#if primeraBloqueada}
    <FocoPagina
      contexto="Necesita tu decisión"
      titulo={`${primeraBloqueada.copia.nombre} está bloqueada`}
      detalle={`Coincide con un elemento bloqueado del catálogo (${primeraBloqueada.copia.revision?.issueCount ?? 0} hallazgos). Desinstalala para mantener tu biblioteca segura.`}
      dato={bloqueadas.length > 1 ? `Hay ${bloqueadas.length} copias que requieren atención` : nombreTipoSingular(primeraBloqueada.copia.tipo)}
    >
      {#snippet acciones()}
        <BotonPagina variante="lleno" tamano="portada" disabled={desinstalando}
          aria-label={`Desinstalar ${primeraBloqueada.copia.nombre}`}
          onclick={() => alDesinstalar(primeraBloqueada.origen, primeraBloqueada.copia.id)}>
          {desinstalando ? 'Moviendo a la Papelera…' : 'Desinstalar'}
        </BotonPagina>
        <BotonPagina variante="suave" tamano="portada" onclick={alCatalogo}>Abrir catálogo</BotonPagina>
      {/snippet}
    </FocoPagina>
  {:else if errorInventario}
    <FocoPagina
      tamano="compacto"
      contexto="Inventario sin actualizar"
      titulo="No se pudo leer tu biblioteca"
      detalle={errorInventario}
    >
      {#snippet acciones()}
        <BotonPagina variante="lleno" tamano="portada" onclick={alReintentarInventario}>Reintentar</BotonPagina>
        <BotonPagina variante="suave" tamano="portada" onclick={alCatalogo}>Abrir catálogo</BotonPagina>
      {/snippet}
    </FocoPagina>
  {:else if destacado}
    <FocoPagina
      contexto={`Recomendada · #${destacado.posicion} más instalada`}
      titulo={destacado.name}
      detalle={destacado.resumenEs || 'Sin descripción disponible en el catálogo.'}
      dato={`${destacado.tipo ? `${nombreTipoSingular(destacado.tipo)} · ` : ''}${destacado.downloadsTotal.toLocaleString('es-CR')} descargas`}
    >
      {#snippet acciones()}
        {#if destacado.catalogoId}
          <BotonPagina variante="lleno" tamano="portada" onclick={(e) => abrir(destacado.catalogoId!, e)}>Ver detalle</BotonPagina>
        {/if}
        <BotonPagina variante={destacado.catalogoId ? 'suave' : 'lleno'} tamano="portada" onclick={alCatalogo}>Explorar catálogo</BotonPagina>
      {/snippet}
    </FocoPagina>
  {:else if cargando}
    <FocoPagina
      tamano="compacto"
      contexto="Biblioteca"
      titulo="Cargando recomendaciones…"
      detalle="Consultando el ranking y tu inventario local."
    />
  {:else}
    <FocoPagina
      tamano="compacto"
      contexto="Biblioteca"
      titulo="Tu biblioteca está lista"
      detalle={errorRanking || 'Explorá el catálogo para sumar skills, agentes, comandos, MCPs o plugins a tus proyectos.'}
    >
      {#snippet acciones()}
        <BotonPagina variante="lleno" tamano="portada" onclick={alCatalogo}>Abrir catálogo</BotonPagina>
        {#if enTauri}
          <BotonPagina variante="suave" tamano="portada" onclick={() => cargarRanking(true)}>Actualizar ranking</BotonPagina>
        {/if}
      {/snippet}
    </FocoPagina>
  {/if}
{/snippet}

<div class="portada-skills">
  <div class="portada-cuerpo" class:con-detalle={!!seleccionado}>
    <PaginaQuimera etiqueta="Portada de biblioteca" {foco}>
      {#if resumenLinea}
        <p class="resumen-callado">{resumenLinea}</p>
      {/if}

      {#if bloqueadas.length > 0}
        <SeccionPagina titulo="Copias que requieren atención" cuenta={bloqueadas.length}>
          <div class="avisos-seguridad">
            {#each bloqueadas as { copia, origen: origenCopia } (`${origenCopia}:${copia.id}`)}
              <AvisoCopiaBiblioteca {copia} {desinstalando} enPortada alDesinstalar={() => alDesinstalar(origenCopia, copia.id)} />
            {/each}
          </div>
        </SeccionPagina>
      {/if}

      {#if recientes.length}
        <SeccionPagina titulo="Lo que ya tenés" cuenta={instaladas ?? recientes.length}>
          <ul class="lista-plana" use:navegarFilas>
            {#each recientes as item (item.id)}
              <li>
                <FilaPagina
                  nombre={item.name}
                  estado={`${nombreTipoSingular(item.tipo)} · ${item.description || 'Instalada en tu equipo'}`}
                  tono="listo"
                  dato={formatearFechaCortaUnix(item.actualizadoEn)}
                  onclick={() => alVerInstalado(item.id)}
                >
                  {#snippet marca()}<Icono nombre="libro" tamano={20} />{/snippet}
                  {#snippet acciones()}
                    <BotonPagina variante="discreto" tamano="fila" onclick={() => alVerInstalado(item.id)}>Abrir</BotonPagina>
                  {/snippet}
                </FilaPagina>
              </li>
            {/each}
          </ul>
        </SeccionPagina>
      {/if}

      <SeccionPagina titulo="Lo más usado">
        {#snippet accion()}
          {#if ranking?.items.length}
            <BotonPagina variante="discreto" tamano="fila" onclick={alRankings}>Ver rankings</BotonPagina>
          {/if}
        {/snippet}
        {#if ranking?.items.length}
          <ol class="lista-plana ranking-portada" use:navegarFilas={'button[data-fila]'}>
            {#each ranking.items as item (`${item.posicion}:${item.path}:${item.name}`)}
              {@const id = item.catalogoId}
              <li>
                <FilaPagina
                  nombre={item.name}
                  estado={item.resumenEs || (item.tipo ? nombreTipoSingular(item.tipo) : 'Elemento del ranking')}
                  urge={item.skillspector?.recommendation === 'CAUTION' || item.skillspector?.recommendation === 'DO_NOT_INSTALL'}
                  lectura={`${item.name} · ${item.skillspector?.recommendation === 'CAUTION' ? 'Precaución · ' : item.skillspector?.recommendation === 'DO_NOT_INSTALL' ? 'Bloqueado · ' : ''}${item.resumenEs || (item.tipo ? nombreTipoSingular(item.tipo) : 'Elemento del ranking')} · ${item.downloadsTotal.toLocaleString('es-CR')} descargas`}
                  tono="pendiente"
                  dato={`${item.downloadsTotal.toLocaleString('es-CR')} descargas`}
                  disabled={!id}
                  onclick={e => { if (id) void abrir(id, e); }}
                >
                  {#snippet marca()}<span class="num-pos">#{item.posicion}</span>{/snippet}
                  {#snippet acciones()}
                    {#if item.skillspector?.recommendation === 'CAUTION'}
                      <span class="estado-ranking">Precaución</span>
                    {:else if item.skillspector?.recommendation === 'DO_NOT_INSTALL'}
                      <span class="estado-ranking">Bloqueado</span>
                    {/if}
                    {#if id}
                      <BotonPagina variante="discreto" tamano="fila" onclick={e => void abrir(id, e)}>Ver</BotonPagina>
                    {/if}
                  {/snippet}
                </FilaPagina>
              </li>
            {/each}
          </ol>
          {#if errorRanking}<p class="nota-error" role="alert">{errorRanking} · Sin actualizar</p>{/if}
        {:else if !cargando}
          <VacioPagina frase={errorRanking || 'Sin resultados del ranking.'}>
            {#snippet accion()}
              {#if enTauri}
                <BotonPagina variante="suave" tamano="fila" onclick={() => cargarRanking(true)}>Actualizar ranking</BotonPagina>
              {:else}
                <BotonPagina variante="suave" tamano="fila" onclick={alCatalogo}>Abrir catálogo</BotonPagina>
              {/if}
            {/snippet}
          </VacioPagina>
        {/if}
      </SeccionPagina>

      <details use:plegable class="como-funciona" bind:open={ayudaAbierta}>
        <summary>
          <span>Cómo funciona</span>
          <IndicadorDespliegue abierto={ayudaAbierta} />
        </summary>
        <div class="como-cuerpo">
          <p>El ranking muestra instalaciones registradas por su fuente. El inventario de arriba se lee del equipo y del proyecto seleccionado.</p>
          {#if uso}
            <ul class="agentes">
              {#each uso.agentesSoportados as agente (agente.id)}
                <li><strong>{agente.nombre}</strong><span>{agente.notaReal || agente.entrega}</span></li>
              {/each}
            </ul>
          {:else if errorUso && contexto.proyecto}
            <p class="nota-error" role="alert">{errorUso}</p>
            <BotonPagina variante="discreto" tamano="fila" onclick={() => { if (contexto.proyecto) void cargarUso(contexto.proyecto.id); }}>
              Reintentar uso en agentes
            </BotonPagina>
          {/if}
        </div>
      </details>
    </PaginaQuimera>

    {#if seleccionado}
      <div class="panel-inspector">
        {#key seleccionado}
          <InspectorBiblioteca {teclado} enfocar={teclado} alCerrar={cerrar}>
            <DetalleElemento {detalle} {cargandoDetalle} {errorDetalle} contextoInstalacion={contexto}
              alCerrar={cerrar} alReintentarDetalle={() => abrir(seleccionado)} />
          </InspectorBiblioteca>
        {/key}
      </div>
    {/if}
  </div>
</div>

<style>
  .portada-skills { flex: 1; min-height: 0; min-width: 0; display: flex; flex-direction: column; }
  .portada-cuerpo { flex: 1; min-height: 0; min-width: 0; display: flex; }
  .panel-inspector { flex: 0 0 clamp(320px, 38%, 480px); min-width: 0; min-height: 0; overflow: auto; background: var(--hoy-fila); }
  .resumen-callado { margin: -10px 0 0; color: var(--txt2); font-size: 14px; font-variant-numeric: tabular-nums; overflow-wrap: anywhere; }
  .avisos-seguridad { display: grid; gap: 8px; }
  .lista-plana { list-style: none; margin: 0; padding: 0; display: grid; gap: 2px; }
  .lista-plana :global(.identidad small) { overflow-wrap: anywhere; }
  .portada-cuerpo :global(.pagina-quimera > .ancho > .foco) { padding-inline-start: clamp(20px, 3.6cqi, 48px); }
  .ranking-portada :global(.dato) { font-size: 13px; font-weight: 400; }
  .estado-ranking { color: var(--hoy-rojo-texto); font-size: 13px; }
  .num-pos { font: 600 14px/1 var(--sans); font-variant-numeric: tabular-nums; color: var(--txt2); }
  .nota-error { margin: 8px 0 0; font-size: 13px; color: var(--hoy-rojo-texto); }
  .como-funciona { border-top: 1px solid color-mix(in srgb, var(--linea) 60%, transparent); padding-top: 16px; color: var(--txt2); font-size: 14px; }
  .como-funciona summary { display: inline-flex; align-items: center; gap: 6px; list-style: none; font-weight: 600; color: var(--txt2); cursor: default; }
  .como-funciona summary::-webkit-details-marker { display: none; }
  .como-funciona summary:hover { color: var(--txt); }
  .como-funciona summary:focus-visible { outline: 2px solid var(--hoy-titulo); outline-offset: 3px; border-radius: 6px; }
  .como-cuerpo { display: grid; gap: 10px; margin-top: 10px; max-width: 68ch; }
  .como-cuerpo p { margin: 0; line-height: 1.5; }
  .agentes { display: grid; gap: 6px; margin: 0; padding: 0; list-style: none; font-size: 13px; }
  .agentes li { display: flex; flex-wrap: wrap; gap: 4px 10px; }
  .agentes strong { color: var(--txt); }
  @container biblioteca (max-width: 820px) { .portada-cuerpo.con-detalle { flex-direction: column; }
  .panel-inspector { flex: 0 0 auto; max-height: 55vh; }
  }
</style>
