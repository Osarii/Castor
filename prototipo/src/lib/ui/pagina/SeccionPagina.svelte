<script lang="ts">
  import type { Snippet } from 'svelte';
  import IndicadorDespliegue from './IndicadorDespliegue.svelte';
  let { titulo, cuenta, accion, children, plegable = false, abierta = $bindable(true) }: {
    titulo: string; cuenta?: string | number; accion?: Snippet; children: Snippet; plegable?: boolean; abierta?: boolean;
  } = $props();
  const id = $props.id();
</script>
<section aria-labelledby={`${id}-titulo`}>
  <header>
    <h2 id={`${id}-titulo`}>
      {#if plegable}<button type="button" aria-expanded={abierta} aria-controls={`${id}-contenido`} onclick={() => abierta = !abierta}>{titulo}<IndicadorDespliegue abierto={abierta} /></button>{:else}{titulo}{/if}
    </h2>
    {#if cuenta !== undefined}<span class="cuenta">{cuenta}</span>{/if}
    {#if accion}<div class="accion">{@render accion()}</div>{/if}
  </header>
  <div id={`${id}-contenido`} hidden={plegable && !abierta}>{@render children()}</div>
</section>
<style>
  section { min-width:0; }
  header { display:flex; flex-wrap:wrap; align-items:baseline; gap:12px; margin-bottom:8px; }
  h2 { margin:0; color:var(--hoy-titulo); font:700 21px var(--titulo); letter-spacing:-.015em; overflow-wrap:anywhere; }
  h2 button { display:flex; gap:8px; align-items:center; padding:0; text-align:start; font:inherit; color:inherit; }
  h2 button:focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:3px; }
  .cuenta { color:var(--txt2); font-size:14px; }
  .accion { margin-inline-start:auto; }
</style>
