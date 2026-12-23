<script lang="ts">
  import { plegable } from '$lib/ui/transicion';
  import { untrack } from 'svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import IndicadorDespliegue from '$lib/ui/pagina/IndicadorDespliegue.svelte';
  import { formatearBytes, nombreTipoSingular } from './catalogoModelo';
  import { limpiarErrorBiblioteca } from './catalogoServicio';
  import { servicioInstalacion } from './instalacionServicio';
  import { enTauri as esEntornoTauri } from '$lib/util/tauri';
  import {
    elementosConCamposIgnorados,
    etiquetaEstadoAgente,
    porcentajeContexto,
    type EstadoUsoAgentes,
  } from './usoAgentesModelo';

  let {
    proyectoId,
    firmaInstalados = '',
  }: {
    proyectoId: string;
    firmaInstalados?: string;
  } = $props();

  const enTauri = esEntornoTauri();

  let estado = $state<EstadoUsoAgentes | null>(null);
  let cargando = $state(false);
  let error = $state('');
  let detalleAbierto = $state(false);
  let turno = 0;

  async function cargar(idProyecto: string) {
    const actual = ++turno;
    cargando = true;
    error = '';
    try {
      const datos = await servicioInstalacion().obtenerEstadoUsoAgentes(idProyecto);
      if (actual === turno) estado = datos;
    } catch (e) {
      if (actual === turno) {
        estado = null;
        error = limpiarErrorBiblioteca(e, 'No se pudo consultar cómo reciben los agentes lo instalado.');
      }
    } finally {
      if (actual === turno) cargando = false;
    }
  }

  $effect(() => {
    const id = proyectoId;
    const _firma = firmaInstalados;
    void _firma;
    untrack(() => {
      if (!id || !enTauri) {
        estado = null;
        error = '';
        cargando = false;
        return;
      }
      void cargar(id);
    });
  });

  const conIgnorados = $derived(estado ? elementosConCamposIgnorados(estado) : []);
  const pctContexto = $derived(
    estado ? porcentajeContexto(estado.bytesContexto, estado.limiteContexto) : 0,
  );
  const elementosActivos = $derived(estado ? estado.elementos.filter(el => el.integro) : []);
</script>

{#if enTauri}
  <section class="uso-agentes" aria-label="Uso de instalados en Claude, Codex y Gravity">
    <header class="cabecera">
      <div class="titulo-grupo">
        <div class="fila-titulo">
          <h2>Uso en agentes (Claude, Codex y Gravity)</h2>
          {#if estado}
            <span class="estado-uso" class:activo={estado.activo}>
              {estado.activo ? 'Activo en implementador' : 'Sin cambios en agentes'}
            </span>
            {#if estado.pendientePruebaReal}
              <span class="aviso-prueba">Falta prueba con agentes reales</span>
            {/if}
          {/if}
        </div>
        <p class="nota">
          {#if estado?.activo}
            Se copian {estado.totalArchivosAportados}
            {estado.totalArchivosAportados === 1 ? 'archivo' : 'archivos'} a
            <span class="mono">{estado.carpetaAportes}</span> al iniciar cada tarea del implementador
            ({formatearBytes(estado.bytesContexto)} / {formatearBytes(estado.limiteContexto)} de contexto · {pctContexto}%).
          {:else}
            Mientras no haya elementos instalados en este proyecto, los agentes trabajan exactamente igual que antes.
          {/if}
        </p>
        {#if estado?.activo}
          <div
            class="pista-contexto"
            role="progressbar"
            aria-label="Uso del límite de contexto de biblioteca"
            aria-valuenow={pctContexto}
            aria-valuemin={0}
            aria-valuemax={100}
          >
            <span class="relleno-contexto" class:alto={pctContexto >= 85} style={`transform: scaleX(${Math.max(0, Math.min(100, pctContexto)) / 100})`}></span>
          </div>
        {/if}
      </div>

      <BotonPagina variante="discreto" tamano="fila" disabled={cargando} ocupado={cargando} textoOcupado="Comprobando…" onclick={() => { void cargar(proyectoId); }}>
        Comprobar
      </BotonPagina>
    </header>

    {#if error}
      <p class="aviso-error" role="alert"><strong>No se pudo comprobar la entrega a agentes:</strong> {error}</p>
    {:else if cargando && !estado}
      <p class="nota" role="status">Comprobando compatibilidad con agentes…</p>
    {:else if estado}
      {#if estado.problemasIntegridad.length > 0}
        <p class="aviso-error" role="alert">
          <strong>Integridad por revisar:</strong> {estado.problemasIntegridad.join(' ')}
        </p>
      {/if}

      <ul class="lista-agentes" aria-label="Compatibilidad por agente">
        {#each estado.agentesSoportados as ag (ag.id)}
          {@const badge = etiquetaEstadoAgente(ag.estado)}
          <li>
            <div class="agente-top">
              <strong>{ag.nombre}</strong>
              <span class="estado-agente" class:activo={badge.clase === 'trabajando'} class:alerta={badge.clase === 'necesita' || badge.clase === 'error'}>
                {badge.texto}
              </span>
            </div>
            <p class="desc">{ag.entrega}</p>
            <p class="nota">{ag.restricciones}</p>
            {#if ag.notaReal}<p class="nota-real">{ag.notaReal}</p>{/if}
          </li>
        {/each}
      </ul>

      {#if conIgnorados.length > 0}
        <p class="aviso-seguridad" role="status">
          <strong>Campos del catálogo ignorados por seguridad:</strong>
          {#each conIgnorados as el, i (el.id)}
            {i > 0 ? ' · ' : ''}{el.name} ({el.camposIgnorados.join(', ')})
          {/each}
        </p>
      {/if}

      <p class="nota-mcp">
        <Icono nombre="candado" tamano={15} />
        <span>
          <strong>MCPs y plugins:</strong>
          {#if (estado.reforzadosActivos ?? 0) > 0}
            {estado.reforzadosActivos} {estado.reforzadosActivos === 1 ? 'activo' : 'activos'}
            ({estado.servidoresMcpActivos ?? 0} {estado.servidoresMcpActivos === 1 ? 'servidor MCP' : 'servidores MCP'}).
          {:else}
            ninguno activo en este proyecto (apagados por defecto).
          {/if}
          Los servidores MCP solo se entregan al implementador de Claude dentro del aislamiento;
          en Codex y Gravity quedan bloqueados por seguridad.
        </span>
      </p>

      <details use:plegable class="desplegable" bind:open={detalleAbierto}>
        <summary>
          <span>
            Ver detalles de entrega ({elementosActivos.length}
            {elementosActivos.length === 1 ? 'elemento activo' : 'elementos activos'} y reglas)
          </span>
          <IndicadorDespliegue abierto={detalleAbierto} />
        </summary>

        <div class="detalle-cuerpo">
          <ul class="reglas">
            {#each estado.reglas as regla (regla)}
              <li>{regla}</li>
            {/each}
          </ul>

          {#if elementosActivos.length > 0}
            <ul class="lista-aportes" aria-label="Archivos aportados al implementador">
              {#each elementosActivos as el (el.id)}
                <li>
                  <div class="aporte-top">
                    <strong>{el.name}</strong>
                    <span class="nota">{nombreTipoSingular(el.tipo)}</span>
                    {#if el.camposIgnorados.length > 0}
                      <span class="nota-real">Ignora: {el.camposIgnorados.join(', ')}</span>
                    {/if}
                  </div>
                  <p class="rutas mono">{el.rutasAportes.join(' · ')}</p>
                </li>
              {/each}
            </ul>
          {/if}
        </div>
      </details>
    {/if}
  </section>
{/if}

<style>
  .uso-agentes { display: grid; gap: 14px; padding-top: 18px; border-top: 1px solid color-mix(in srgb, var(--linea) 60%, transparent); min-width: 0; }
  .cabecera { display: flex; flex-wrap: wrap; align-items: flex-start; justify-content: space-between; gap: 8px 16px; }
  .titulo-grupo { display: grid; gap: 4px; min-width: 0; flex: 1 1 20rem; }
  .fila-titulo { display: flex; flex-wrap: wrap; align-items: baseline; gap: 6px 10px; }
  h2 { margin: 0; font: 700 21px/1.15 var(--titulo); letter-spacing: -0.015em; color: var(--hoy-titulo); }
  .estado-uso { font-size: 13px; color: var(--txt2); }
  .estado-uso.activo { color: var(--hoy-verde); font-weight: 500; }
  .aviso-prueba, .nota-real, .alerta { font-size: 13px; color: var(--hoy-rojo-texto); margin: 0; }
  .nota, .desc { margin: 0; font-size: 13px; color: var(--txt2); line-height: 1.45; overflow-wrap: anywhere; }
  .desc { color: var(--txt); font-size: 14px; }
  .pista-contexto { height: 7px; max-width: 22rem; margin-top: 4px; border-radius: 4px; background: var(--figura-pendiente); overflow: hidden; }
  .relleno-contexto { display: block; width: 100%; height: 100%; background: var(--figura-lista); transform-origin: left center; }
  .relleno-contexto.alto { background: var(--figura-atencion); }
  .aviso-error, .aviso-seguridad { margin: 0; padding: 10px 14px; border-radius: 10px; background: var(--hoy-fila); font-size: 13px; color: var(--txt2); line-height: 1.45; }
  .aviso-error strong { color: var(--hoy-rojo-texto); }
  .aviso-seguridad strong { color: var(--txt); }
  .lista-agentes { list-style: none; margin: 0; padding: 0; display: grid; gap: 10px; }
  .lista-agentes li { display: grid; gap: 2px; padding-bottom: 10px; border-bottom: 1px solid color-mix(in srgb, var(--linea) 45%, transparent); }
  .agente-top { display: flex; flex-wrap: wrap; align-items: baseline; gap: 6px 10px; font-size: 15px; }
  .estado-agente { font-size: 13px; color: var(--txt2); }
  .estado-agente.activo { color: var(--hoy-verde); }
  .nota-mcp { margin: 0; display: flex; align-items: flex-start; gap: 8px; font-size: 13px; color: var(--txt2); line-height: 1.45; }
  .nota-mcp :global(.ic) { flex: none; margin-top: 2px; }
  .desplegable { font-size: 13px; color: var(--txt2); }
  .desplegable summary { display: inline-flex; align-items: center; gap: 6px; list-style: none; font-weight: 600; cursor: default; }
  .desplegable summary::-webkit-details-marker { display: none; }
  .detalle-cuerpo { display: grid; gap: 10px; margin-top: 10px; }
  .reglas { margin: 0; padding-inline-start: 18px; display: grid; gap: 4px; line-height: 1.45; }
  .lista-aportes { list-style: none; margin: 0; padding: 0; display: grid; gap: 8px; }
  .aporte-top { display: flex; flex-wrap: wrap; align-items: baseline; gap: 4px 10px; font-size: 14px; }
  .rutas { margin: 2px 0 0; font-size: 13px; color: var(--txt3); overflow-wrap: anywhere; }
</style>
