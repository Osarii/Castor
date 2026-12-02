<script lang="ts">
  import { untrack } from 'svelte';
  import { plegable, suave } from '$lib/ui/transicion';
  import Icono from '$lib/ui/Icono.svelte';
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
  <section class="uso-agentes tarjeta" aria-label="Uso de instalados en Claude, Codex y Gravity">
    <header class="cabecera">
      <div class="titulo-grupo">
        <div class="fila-titulo">
          <Icono nombre="nodo" />
          <h3>Uso en agentes (Claude, Codex y Gravity)</h3>
          {#if estado}
            <span class={`pil ${estado.activo ? 'trabajando' : 'hecha'}`}>
              {estado.activo ? 'Activo en implementador' : 'Sin cambios en agentes'}
            </span>
            {#if estado.pendientePruebaReal}
              <span class="pil necesita">Falta prueba con agentes reales</span>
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
            class="barra-ctx"
            role="progressbar"
            aria-label="Uso del límite de contexto de biblioteca"
            aria-valuenow={pctContexto}
            aria-valuemin={0}
            aria-valuemax={100}
          >
            <span class="barra-ctx-fill" class:alto={pctContexto >= 85} style={`transform: scaleX(${Math.max(0, Math.min(100, pctContexto)) / 100})`}></span>
          </div>
        {/if}
      </div>

      <button
        type="button"
        class="b chico"
        disabled={cargando}
        onclick={() => { void cargar(proyectoId); }}
      >
        <Icono nombre="girando" clase={cargando ? 'gira' : ''} />
        Comprobar
      </button>
    </header>

    {#if error}
      <div class="banda" role="alert" transition:suave|global>
        <Icono nombre="alerta" />
        <div class="tx">
          <strong>No se pudo comprobar la entrega a agentes</strong>
          <span>{error}</span>
        </div>
      </div>
    {:else if cargando && !estado}
      <div class="esqueleto" role="status" aria-label="Comprobando compatibilidad con agentes">
        <i></i><i></i>
      </div>
    {:else if estado}
      {#if estado.problemasIntegridad.length > 0}
        <div class="banda" role="alert" transition:suave|global>
          <Icono nombre="alerta" />
          <div class="tx">
            <strong>Integridad por revisar</strong>
            <span>{estado.problemasIntegridad.join(' ')}</span>
          </div>
        </div>
      {/if}

      <ul class="rejilla-agentes" aria-label="Compatibilidad por agente">
        {#each estado.agentesSoportados as ag (ag.id)}
          {@const badge = etiquetaEstadoAgente(ag.estado)}
          <li class="tarjeta-agente">
            <div class="agente-top">
              <strong>{ag.nombre}</strong>
              <span class={`pil ${badge.clase}`}>{badge.texto}</span>
            </div>
            <p>{ag.entrega}</p>
            <p class="nota">{ag.restricciones}</p>
            <p class="nota-real">{ag.notaReal}</p>
          </li>
        {/each}
      </ul>

      {#if conIgnorados.length > 0}
        <div class="banda aviso" role="status" transition:suave|global>
          <Icono nombre="escudo" />
          <div class="tx">
            <strong>Campos del catálogo ignorados por seguridad</strong>
            <span>
              {#each conIgnorados as el, i (el.id)}
                {i > 0 ? ' · ' : ''}{el.name} ({el.camposIgnorados.join(', ')})
              {/each}
            </span>
          </div>
        </div>
      {/if}

      <div class="nota-mcp">
        <Icono nombre="candado" />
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
      </div>

      <details use:plegable class="desplegable">
        <summary class="con-flecha">
          <Icono nombre="codigo" />
          <span>
            Ver detalles de entrega ({elementosActivos.length}
            {elementosActivos.length === 1 ? 'elemento activo' : 'elementos activos'} y reglas)
          </span>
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
                <li class="aporte-item">
                  <div class="aporte-top">
                    <strong>{el.name}</strong>
                    <span class="pil hecha">{nombreTipoSingular(el.tipo)}</span>
                    {#if el.camposIgnorados.length > 0}
                      <span class="pil necesita">Ignora: {el.camposIgnorados.join(', ')}</span>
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
  .uso-agentes { display: grid; gap: 0.75rem; padding: 0.85rem 1rem; min-width: 0; }
  .cabecera { display: flex; flex-wrap: wrap; align-items: start; justify-content: space-between; gap: 0.5rem 0.75rem; }
  .titulo-grupo { display: grid; gap: 0.35rem; min-width: 0; flex: 1 1 18rem; }
  .fila-titulo { display: flex; flex-wrap: wrap; align-items: center; gap: 0.45rem; }
  .fila-titulo :global(.ic) { color: var(--pri-t); flex: none; }
  h3, p, ul { margin: 0; }
  h3 { font-size: 0.9375rem; font-weight: 650; }
  p { color: var(--txt2); font-size: var(--f-sec); line-height: 1.45; overflow-wrap: anywhere; }
  .barra-ctx { height: 6px; max-width: 24rem; border-radius: var(--r-boton); background: var(--campo); border: 1px solid var(--linea); overflow: hidden; }
  .barra-ctx-fill { display: block; width: 100%; height: 100%; background: var(--pri); border-radius: var(--r-boton); transform-origin: left center; transition: transform var(--t-medio) var(--e-out); }
  .barra-ctx-fill.alto { background: var(--atn); }
  .nota-real { color: var(--atn); font-size: var(--f-etiqueta); }
  .rejilla-agentes { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 14rem), 1fr)); gap: 0.55rem; list-style: none; padding: 0; }
  .tarjeta-agente { display: grid; gap: 0.3rem; padding: 0.65rem 0.75rem; border: 1px solid var(--linea); border-radius: var(--r-sm); background: var(--campo); align-content: start; }
  .agente-top { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.35rem; }
  .agente-top strong { color: var(--txt); font-size: var(--f-base); }
  .desplegable { border-top: 1px solid var(--linea); padding-top: 0.6rem; }
  .desplegable summary { font-size: var(--f-sec); font-weight: 600; color: var(--txt2); }
  .detalle-cuerpo { display: grid; gap: 0.65rem; padding-top: 0.6rem; }
  .reglas { display: grid; gap: 0.25rem; padding-left: 1.1rem; color: var(--txt2); font-size: var(--f-sec); line-height: 1.45; }
  .lista-aportes { display: grid; gap: 0.4rem; list-style: none; padding: 0; }
  .aporte-item { display: grid; gap: 0.25rem; padding: 0.5rem 0.65rem; border: 1px solid var(--linea); border-radius: var(--r-sm); background: var(--campo); }
  .aporte-top { display: flex; flex-wrap: wrap; align-items: center; gap: 0.35rem; }
  .aporte-top strong { color: var(--txt); font-size: var(--f-sec); }
  .rutas { color: var(--txt3); font-size: var(--f-etiqueta); overflow-wrap: anywhere; }
  .nota-mcp { display: flex; align-items: start; gap: 0.5rem; padding: 0.6rem 0.75rem; border: 1px solid var(--linea); border-radius: var(--r-sm); background: var(--campo); font-size: var(--f-sec); color: var(--txt2); line-height: 1.45; }
  .nota-mcp :global(.ic) { flex: none; margin-top: 2px; color: var(--txt3); }
  @container biblioteca (max-width: 520px) {
    .uso-agentes { padding: 0.75rem 0.85rem; }
  }
</style>
