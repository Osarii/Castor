<script lang="ts" generics="P extends Record<string, unknown>">
  import type { Component } from 'svelte';
  import { plegable } from '$lib/ui/transicion';
  let { titulo, descripcion, propiedades, cargar }: {
    titulo: string; descripcion: string; propiedades: P;
    cargar: () => Promise<{ default: Component<P> }>;
  } = $props();
  let abierta = $state(false);
</script>

<details use:plegable ontoggle={e => abierta = e.currentTarget.open}>
  <summary><strong>{titulo}</strong><span>{descripcion}</span></summary>
  {#if abierta}
    <div class="contenido">
      {#await cargar()}<p role="status">Cargando {titulo.toLocaleLowerCase('es')}…</p>
      {:then modulo}<modulo.default {...propiedades} />
      {:catch}<p role="alert">No se pudo abrir esta sección. Ciérrala y vuelve a abrirla para reintentar.</p>{/await}
    </div>
  {/if}
</details>

<style>
  details { min-width:0;border-bottom:1px solid var(--linea); }
  summary { padding:.5rem .25rem .875rem;min-height:2.75rem;cursor:pointer;overflow-wrap:anywhere; }
  summary::marker { color:var(--pri-t); }
  strong { font-size:var(--f-base); }
  span { display:block;margin:.3rem 0 0 1rem;font-size:var(--f-sec);color:var(--txt2);line-height:1.5; }
  summary:hover { background:var(--hover); }
  summary:active { background:var(--campo); }
  summary:focus-visible { outline:2px solid var(--focus-line);outline-offset:2px; }
  .contenido { display:grid;gap:.75rem;padding:.25rem .25rem 1rem;min-width:0; }
</style>
