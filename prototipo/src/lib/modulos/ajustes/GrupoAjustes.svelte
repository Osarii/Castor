<script lang="ts">
  import { plegable } from '$lib/ui/transicion';
  import type { Snippet } from 'svelte';
  import type { NombreIcono } from '$lib/iconos';
  import Icono from '$lib/ui/Icono.svelte';
  let { titulo, icono, abierto = false, children }: { titulo: string; icono: NombreIcono; abierto?: boolean; children: Snippet } = $props();
  let desplegado = $state<boolean | null>(null);
  const visible = $derived(desplegado ?? abierto);
</script>

<details use:plegable open={abierto} ontoggle={(e) => { desplegado = e.currentTarget.open; }}>
  <summary><Icono nombre={icono} /><span>{titulo}</span><Icono nombre="sig" /></summary>
  {#if visible}<div class="contenido">{@render children()}</div>{/if}
</details>

<style>
  details { min-width:0;border:1px solid var(--linea);border-radius:var(--r-panel);background:var(--panel);padding:4px 12px; }
  summary { display:flex;align-items:center;gap:12px;min-height:64px;padding:10px 12px;border-radius:var(--r-control);cursor:pointer;color:var(--txt);list-style:none; }
  summary::-webkit-details-marker { display:none; }
  summary:hover { background:var(--hover); }
  summary:focus-visible { outline:2px solid var(--focus-line);outline-offset:2px; }
  summary > span { flex:1;min-width:0;font-weight:700;font-size:.9375rem; }
  details[open] > summary > :global(.ic:last-child) { transform:rotate(90deg); }
  .contenido { display:grid;gap:16px;padding:8px 8px 20px;min-width:0; }
</style>
