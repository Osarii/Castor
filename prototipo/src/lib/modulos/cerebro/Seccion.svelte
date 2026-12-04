<script lang="ts" generics="P extends Record<string, unknown>">
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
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
      {#await cargar()}<EstadoVacio tipo="cargando" titulo={`Cargando ${titulo.toLocaleLowerCase('es')}…`} />
      {:then modulo}<modulo.default {...propiedades} />
      {:catch}<EstadoVacio tipo="error" titulo="No se pudo abrir esta sección." detalle="Ciérrala y vuelve a abrirla para reintentar." />{/await}
    </div>
  {/if}
</details>

<style>
  details { min-width:0; }
  details + :global(details) { border-top:1px solid var(--linea); }
  summary { padding:var(--s2);min-height:2.75rem;cursor:pointer;overflow-wrap:anywhere; }
  summary::marker { color:var(--pri-t); }
  strong { font-size:var(--f-base); }
  span { display:block;margin:var(--s1) 0 0 var(--s4);font-size:var(--f-sec);color:var(--txt2);line-height:1.5; }
  summary:hover { background:var(--hover); }
  summary:active { background:var(--campo); }
  summary:focus-visible { outline:2px solid var(--focus-line);outline-offset:2px; }
  .contenido { display:grid;gap:.75rem;padding:var(--s2) var(--s3) var(--s4);min-width:0; }
</style>
