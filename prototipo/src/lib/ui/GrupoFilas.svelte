<script lang="ts">
  import type { Snippet } from 'svelte';
  import Icono from './Icono.svelte';
  import { plegable } from './transicion';
  let { titulo, cantidad, children }: { titulo: string; cantidad: number; children?: Snippet } = $props();
</script>

<details use:plegable open={cantidad > 0}>
  <summary><Icono nombre="sig" /><span>{titulo} · {cantidad}</span></summary>
  {#if cantidad}{@render children?.()}{/if}
</details>

<style>
  details { min-width:0; }
  summary { display:flex; align-items:center; gap:5px; min-height:28px; padding:0 6px; border-radius:var(--r-sm); color:var(--txt3); font-size:var(--f-etiqueta); font-weight:600; cursor:default; list-style:none; }
  summary:hover { background:var(--hover); }
  summary::-webkit-details-marker { display:none; }
  summary :global(.ic) { width:12px; height:12px; }
  details[open] summary :global(.ic) { transform:rotate(90deg); }
</style>
