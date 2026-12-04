<script lang="ts">
  import type { Snippet } from 'svelte';
  import Icono from './Icono.svelte';
  import type { NombreIcono } from '$lib/iconos';
  let { titulo, detalle, icono = 'panel', pagina = false, acciones }: { titulo: string; detalle?: string; icono?: NombreIcono; pagina?: boolean; acciones?: Snippet } = $props();
</script>

<header class="cabecera-panel" class:pagina>
  <span class="emblema"><Icono nombre={icono} /></span>
  <div class="identidad"><h2>{titulo}</h2>{#if detalle}<p>{detalle}</p>{/if}</div>
  {#if acciones}<div class="acciones">{@render acciones()}</div>{/if}
</header>

<style>
  .cabecera-panel { display:flex; align-items:center; gap:10px; padding:12px 14px; border-bottom:1px solid var(--linea); background:var(--panel); border-radius:inherit; border-bottom-left-radius:0; border-bottom-right-radius:0; min-width:0; }
  .emblema { display:grid; place-items:center; width:28px; height:28px; flex-shrink:0; border:1px solid var(--linea2); border-radius:8px; background:var(--panel-2); color:var(--pri-t); }
  .emblema :global(.ic) { width:15px; height:15px; }
  .identidad { min-width:0; overflow-wrap:anywhere; }
  .pagina { flex: none; flex-wrap: wrap; padding: var(--s3) var(--s4); }
  .pagina h2 { font-size: var(--f-dialogo); }
  .pagina p { font-size: var(--f-sec); }
  .pagina .identidad { flex: 1 1 9rem; }
  .acciones:empty { display:none; }
  .acciones { display:flex; align-items:center; flex-wrap:wrap; gap:var(--s2); min-width:0; }
  h2 { margin:0; font-size:.8125rem; font-weight:650; line-height:1.4; }
  p { margin:2px 0 0; color:var(--txt3); font-size:.6875rem; overflow-wrap:anywhere; line-height:1.4; }
</style>
