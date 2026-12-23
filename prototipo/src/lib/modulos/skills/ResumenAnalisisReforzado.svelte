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
    <div class="aviso-bloqueado" role="status">
      <Icono nombre="candado" tamano={16} />
      <div class="tx">
        <strong>Sin contenido activable</strong>
        <span>{analisis.motivoNoActivable ?? 'No contiene servidores MCP ni guías seguras activables.'}</span>
      </div>
    </div>
  {/if}

  <div class="rejilla-riesgo">
    <section class="bloque-dato" aria-label="Qué ejecuta">
      <div class="cab">
        <Icono nombre="portatil" tamano={15} />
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
        <Icono nombre="globo" tamano={15} />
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
                <span class="etiqueta-proto">{con.protocolo}</span>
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
        <Icono nombre="alerta" tamano={15} />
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
        <Icono nombre="candado" tamano={15} />
        <strong>Bloqueado permanentemente ({analisis.componentesBloqueados.length})</strong>
      </div>
      <p class="nota">
        Quimera nunca activa hooks, ajustes ni mods, tampoco los que vengan dentro de un plugin.
      </p>
      <ul class="lista-items">
        {#each analisis.componentesBloqueados as comp (`${comp.categoria}-${comp.detalle}`)}
          <li>
            <div class="linea-top">
              <span class="etiqueta-error">{etiquetaCategoriaBloqueada(comp.categoria)}</span>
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
      <Icono nombre="escudo" tamano={15} />
      <strong>Compatibilidad segura por agente</strong>
    </div>
    <ul class="lista-agentes">
      {#each analisis.compatibilidadAgentes as ag (ag.id)}
        {@const badge = etiquetaEstadoAgenteMcp(ag.estado)}
        <li>
          <div class="linea-top">
            <strong>{ag.nombre}</strong>
            <span class="estado-agente" class:activo={badge.clase === 'trabajando'} class:alerta={badge.clase === 'error' || badge.clase === 'necesita'}>
              {badge.texto}
            </span>
          </div>
          <p class="nota">{ag.motivo}</p>
        </li>
      {/each}
    </ul>
  </section>
</div>

<style>
  .analisis { display: grid; gap: 14px; min-width: 0; }
  .analisis.compacto { gap: 12px; }
  .aviso-bloqueado { display: flex; align-items: flex-start; gap: 8px; padding: 10px 12px; border-radius: 10px; background: var(--hoy-fondo); font-size: 13px; }
  .aviso-bloqueado .tx { display: grid; gap: 2px; }
  .aviso-bloqueado > :global(.ic), .aviso-bloqueado strong { color: var(--hoy-rojo-texto); }
  .aviso-bloqueado span { color: var(--txt2); }
  .rejilla-riesgo { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 16rem), 1fr)); gap: 14px; min-width: 0; }
  .bloque-dato { display: grid; gap: 8px; padding: 12px 14px; border-radius: 12px; background: var(--hoy-fondo); align-content: start; min-width: 0; }
  .cab { display: flex; align-items: center; gap: 8px; font-size: 14px; color: var(--txt); }
  .bloque-dato.peligro .cab { color: var(--hoy-rojo-texto); }
  .lista-items, .lista-agentes { list-style: none; margin: 0; padding: 0; display: grid; gap: 8px; font-size: 13px; color: var(--txt2); }
  .lista-items li + li, .lista-agentes li + li { padding-top: 8px; border-top: 1px solid color-mix(in srgb, var(--linea) 45%, transparent); }
  .linea-top { display: flex; flex-wrap: wrap; align-items: baseline; justify-content: space-between; gap: 4px 10px; }
  .destino { color: var(--txt); overflow-wrap: anywhere; }
  .etiqueta-proto, .etiqueta-error, .estado-agente { font-size: 13px; font-weight: 500; color: var(--txt2); }
  .etiqueta-error, .estado-agente.alerta, .aviso-inline { color: var(--hoy-rojo-texto); }
  .estado-agente.activo { color: var(--hoy-verde); }
  .cmd { margin: 4px 0 0; padding: 8px 10px; border-radius: 8px; background: var(--hoy-fila); color: var(--txt); font: 400 13px/1.45 var(--mono); white-space: pre-wrap; overflow-wrap: anywhere; user-select: text; }
  .aviso-inline, .nota { margin: 2px 0 0; font-size: 13px; line-height: 1.45; overflow-wrap: anywhere; }
  .nota { color: var(--txt2); }
</style>
