<script lang="ts">
  import type { Snippet } from 'svelte';
  let { nombre, estado, tono = 'pendiente', dato, marca, acciones, urge = false, onclick, oncontextmenu, disabled = false, lectura }: {
    nombre: string; estado: string; tono?: 'listo' | 'trabaja' | 'atencion' | 'pendiente' | 'error'; dato?: string;
    marca?: Snippet; acciones?: Snippet; urge?: boolean; onclick?: (evento: MouseEvent) => void;
    oncontextmenu?: (evento: MouseEvent) => void; disabled?: boolean; lectura?: string;
  } = $props();
</script>
<div class="fila-pagina" class:urge>
  <button type="button" class="abrir" data-fila {onclick} {oncontextmenu} {disabled} aria-label={lectura}>
    {#if marca}<span class="marca">{@render marca()}</span>{/if}
    <span class="identidad"><strong>{nombre}</strong><small data-tono={tono}>{estado}</small></span>
  </button>
  {#if acciones}<div class="acciones">{@render acciones()}</div>{/if}
  {#if dato}<span class="dato">{dato}</span>{/if}
</div>
<style>
  .fila-pagina { display:flex; align-items:center; gap:14px; min-height:58px; margin-inline:-12px; padding-inline-end:12px; border-radius:12px; }
  .fila-pagina:hover, .fila-pagina:focus-within { background:var(--hoy-fila); }
  .abrir { flex:1; display:flex; align-items:center; gap:16px; min-width:0; padding:8px 0 8px 12px; border-radius:12px; text-align:start; }
  .abrir:focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:-2px; }
  .abrir:disabled { opacity:.6; }
  .marca { display:grid; place-items:center; flex:none; width:42px; }
  .identidad { display:grid; min-width:0; overflow-wrap:anywhere; }
  strong { color:var(--txt); font-size:17px; font-weight:600; line-height:1.3; }
  small { color:var(--txt2); font-size:14px; }
  small[data-tono='trabaja'] { color:var(--hoy-verde); }
  small[data-tono='atencion'], small[data-tono='error'] { color:var(--hoy-rojo-texto); }
  .acciones { display:flex; flex-wrap:wrap; justify-content:flex-end; gap:6px; max-width:240px; opacity:0; }
  .fila-pagina:hover .acciones, .fila-pagina:focus-within .acciones, .urge .acciones { opacity:1; }
  .dato { color:var(--txt2); font-size:17px; font-weight:600; text-align:end; font-variant-numeric:tabular-nums; overflow-wrap:anywhere; }
  @media (hover:none) { .acciones { opacity:1; } }
  @container (max-width:520px) { .fila-pagina { flex-wrap:wrap; gap:8px; } .abrir { flex-basis:65%; } .acciones { max-width:100%; margin-inline-start:auto; } .dato { flex-basis:100%; padding-bottom:8px; } }
</style>
