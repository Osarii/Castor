<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  import {
    etiquetaCategoriaBloqueada,
    etiquetaEstadoAgenteMcp,
    type AnalisisReforzado,
  } from './reforzadoModelo';

  let {
    analisis,
    compacto = false,
  }: {
    analisis: AnalisisReforzado;
    compacto?: boolean;
  } = $props();
</script>

<div class="analisis" class:compacto>
  {#if !analisis.tieneContenidoActivable}
    <div class="banda" role="status">
      <Icono nombre="candado" />
      <div class="tx">
        <strong>Sin contenido activable</strong>
        <span>
          {analisis.motivoNoActivable ?? 'No contiene servidores MCP ni guías seguras activables.'}
        </span>
      </div>
    </div>
  {/if}

  <div class="rejilla-riesgo">
    <section class="bloque-dato" aria-label="Qué ejecuta">
      <div class="cab">
        <Icono nombre="portatil" />
        <strong>Qué ejecuta ({analisis.ejecuciones.length})</strong>
      </div>
      {#if analisis.ejecuciones.length === 0}
        <p class="nota">No declara ejecutables locales (stdio).</p>
      {:else}
        <ul class="lista-items">
          {#each analisis.ejecuciones as ej (`${ej.servidor}-${ej.comando}-${ej.archivoOrigen}`)}
            <li>
              <div class="linea-top">
                <strong class="mono">{ej.servidor}</strong>
                <span class="nota mono">{ej.archivoOrigen}</span>
              </div>
              <pre class="cmd"><code>{ej.comando}{ej.args.length ? ` ${ej.args.join(' ')}` : ''}</code></pre>
              {#if ej.aviso}
                <p class="aviso-inline">{ej.aviso}</p>
              {/if}
            </li>
          {/each}
        </ul>
      {/if}
    </section>

    <section class="bloque-dato" aria-label="A qué se conecta">
      <div class="cab">
        <Icono nombre="globo" />
        <strong>A qué se conecta ({analisis.conexiones.length})</strong>
      </div>
      {#if analisis.conexiones.length === 0}
        <p class="nota">No declara direcciones remotas ni registros de paquetes.</p>
      {:else}
        <ul class="lista-items">
          {#each analisis.conexiones as con (`${con.destino}-${con.protocolo}-${con.motivo}`)}
            <li>
              <div class="linea-top">
                <span class="mono destino">{con.destino}</span>
                <span class="pil necesita">{con.protocolo}</span>
              </div>
              <p class="nota">{con.motivo}</p>
            </li>
          {/each}
        </ul>
      {/if}
      {#if analisis.variablesEntorno.length > 0}
        <p class="nota">
          Variables declaradas: <span class="mono">{analisis.variablesEntorno.join(', ')}</span>.
          Quimera no inyecta tus secretos automáticamente.
        </p>
      {/if}
    </section>
  </div>

  {#if analisis.servidoresMcp.some(s => !s.permitidoActivar)}
    <section class="bloque-dato peligro" aria-label="Servidores MCP rechazados por seguridad">
      <div class="cab">
        <Icono nombre="alerta" />
        <strong>Servidores MCP rechazados por seguridad</strong>
      </div>
      <ul class="lista-items">
        {#each analisis.servidoresMcp.filter(s => !s.permitidoActivar) as srv (srv.nombre)}
          <li>
            <strong class="mono">{srv.nombre}</strong>: {srv.motivoBloqueo}
          </li>
        {/each}
      </ul>
    </section>
  {/if}

  {#if analisis.componentesBloqueados.length > 0}
    <section class="bloque-dato peligro" aria-label="Componentes bloqueados permanentemente">
      <div class="cab">
        <Icono nombre="candado" />
        <strong>Bloqueado permanentemente ({analisis.componentesBloqueados.length})</strong>
      </div>
      <p class="nota">
        Quimera nunca activa hooks, ajustes ni mods, tampoco los que vengan dentro de un plugin.
      </p>
      <ul class="lista-items">
        {#each analisis.componentesBloqueados as comp (`${comp.categoria}-${comp.detalle}`)}
          <li>
            <div class="linea-top">
              <span class="pil error">{etiquetaCategoriaBloqueada(comp.categoria)}</span>
              <span class="mono">{comp.detalle}</span>
            </div>
            <p class="nota">{comp.motivo}</p>
          </li>
        {/each}
      </ul>
    </section>
  {/if}

  <section class="bloque-dato" aria-label="Compatibilidad segura por agente">
    <div class="cab">
      <Icono nombre="escudo" />
      <strong>Compatibilidad segura por agente</strong>
    </div>
    <ul class="rejilla-agentes">
      {#each analisis.compatibilidadAgentes as ag (ag.id)}
        {@const badge = etiquetaEstadoAgenteMcp(ag.estado)}
        <li class="agente-card">
          <div class="linea-top">
            <strong>{ag.nombre}</strong>
            <span class={`pil ${badge.clase}`}>{badge.texto}</span>
          </div>
          <p class="nota">{ag.motivo}</p>
        </li>
      {/each}
    </ul>
  </section>
</div>

<style>
  .analisis { display: grid; gap: 0.75rem; min-width: 0; }
  .analisis.compacto { gap: 0.55rem; }
  .rejilla-riesgo { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 17rem), 1fr)); gap: 0.65rem; min-width: 0; }
  .bloque-dato { display: grid; gap: 0.45rem; padding: 0.7rem 0.8rem; border: 1px solid var(--linea); border-radius: var(--r-sm); background: var(--campo); align-content: start; min-width: 0; }
  .bloque-dato.peligro { border-color: color-mix(in srgb, var(--rojo) 45%, var(--linea)); background: var(--rojof); }
  .cab { display: flex; flex-wrap: wrap; align-items: center; gap: 0.4rem; font-size: var(--f-base); color: var(--txt); }
  .cab :global(.ic) { color: var(--txt3); flex: none; }
  .bloque-dato.peligro .cab :global(.ic) { color: var(--rojo); }
  .lista-items { display: grid; gap: 0.5rem; list-style: none; margin: 0; padding: 0; font-size: var(--f-sec); color: var(--txt2); }
  .lista-items li { display: grid; gap: 0.25rem; min-width: 0; }
  .lista-items li + li { padding-top: 0.5rem; border-top: 1px solid color-mix(in srgb, var(--linea) 65%, transparent); }
  .linea-top { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.35rem; }
  .destino { color: var(--txt); overflow-wrap: anywhere; }
  .cmd { margin: 0; padding: 0.45rem 0.6rem; border: 1px solid var(--linea); border-radius: var(--r-sm); background: var(--panel); color: var(--txt); font: 400 0.75rem/1.45 var(--mono); white-space: pre-wrap; overflow-wrap: anywhere; user-select: text; }
  .aviso-inline { margin: 0; font-size: var(--f-etiqueta); color: var(--atn); line-height: 1.4; }
  .nota { margin: 0; font-size: var(--f-sec); color: var(--txt3); line-height: 1.45; overflow-wrap: anywhere; }
  .rejilla-agentes { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 13rem), 1fr)); gap: 0.45rem; list-style: none; margin: 0; padding: 0; }
  .agente-card { display: grid; gap: 0.25rem; padding: 0.55rem 0.65rem; border: 1px solid var(--linea); border-radius: var(--r-sm); background: var(--panel); align-content: start; }
  .agente-card strong { color: var(--txt); font-size: var(--f-sec); }
</style>
