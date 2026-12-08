<script lang="ts">
  import { plegable } from '$lib/ui/transicion';
  import { seccionesInforme, type Analisis } from './importacionModelo';
  import SeccionesInforme from './SeccionesInforme.svelte';
  import ValorCopiableInforme from './ValorCopiableInforme.svelte';

  let { informe, rama, pruebasBase, tecnologias }: {
    informe: Analisis['informe']; rama: string; pruebasBase: Analisis['pruebas_base']; tecnologias: import('svelte').Snippet;
  } = $props();
</script>

<dl>
  <dt>Tecnologías</dt><dd>{@render tecnologias()}</dd>
  <dt>Rama de trabajo</dt><dd>{#if rama}<code class="seleccionable">{rama}</code>{:else}Sin rama registrada.{/if}</dd>
  <dt>Pruebas automáticas de importación</dt>
  <dd>
    {#if pruebasBase?.comando}
      <ValorCopiableInforme valor={pruebasBase.comando} tipo="comando" />
    {:else if !pruebasBase?.resultado}
      <p>No hay un resultado de pruebas registrado.</p>
    {/if}
    {#if pruebasBase?.resultado}<p class="seleccionable resultado">{pruebasBase.resultado}</p>{/if}
    {#if pruebasBase?.evidencia}
      <details use:plegable>
        <summary>Ver salida de las pruebas</summary>
        <pre class="seleccionable">{pruebasBase.evidencia}</pre>
      </details>
    {/if}
  </dd>
  <dt>Cómo se ejecuta</dt>
  <dd><SeccionesInforme secciones={seccionesInforme(informe.ejecucion, informe.ejecucion_detalle)} vacio="Sin instrucciones de ejecución registradas." /></dd>
  <dt>Pruebas</dt>
  <dd><SeccionesInforme secciones={seccionesInforme(informe.pruebas, informe.pruebas_detalle)} vacio="Sin información de pruebas registrada." /></dd>
</dl>

<style>
  dl { display:grid; grid-template-columns:132px minmax(0, 1fr); margin:4px 0 0; }
  dt, dd { padding:7px 0; border-top:1px solid var(--linea); }
  dt { padding-inline-end:10px; color:var(--txt2); font-size:12px; user-select:none; }
  dd { margin:0; overflow-wrap:anywhere; }
  p { margin:0; }
  .resultado { margin-top:3px; }
  code { font-size:12px; }
  details { margin-top:5px; }
  pre { white-space:pre-wrap; margin:5px 0 0; }
</style>
