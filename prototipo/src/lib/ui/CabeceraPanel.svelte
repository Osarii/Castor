<script lang="ts">
  import Icono from './Icono.svelte';
  import type { NombreIcono } from '$lib/iconos';
  let { titulo, detalle, icono = 'panel' }: { titulo: string; detalle?: string; icono?: NombreIcono } = $props();
</script>

<header class="cabecera-panel">
  <span class="emblema"><Icono nombre={icono} /></span>
  <div><h2>{titulo}</h2>{#if detalle}<p>{detalle}</p>{/if}</div>
</header>

<style>
  .cabecera-panel { display:flex; align-items:center; gap:10px; padding:12px 14px; border-bottom:1px solid var(--linea); background:var(--panel); border-radius:inherit; border-bottom-left-radius:0; border-bottom-right-radius:0; min-width:0; }
  .emblema { display:grid; place-items:center; width:28px; height:28px; flex-shrink:0; border:1px solid var(--linea2); border-radius:8px; background:var(--panel-2); color:var(--pri-t); }
  .emblema :global(.ic) { width:15px; height:15px; }
  .cabecera-panel > div { min-width:0; }
  h2 { margin:0; font-size:.8125rem; font-weight:650; line-height:1.4; }
  p { margin:2px 0 0; color:var(--txt3); font-size:.6875rem; overflow-wrap:anywhere; line-height:1.4; }
</style>
