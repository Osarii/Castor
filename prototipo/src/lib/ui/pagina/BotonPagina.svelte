<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { HTMLButtonAttributes } from 'svelte/elements';
  let { children, variante = 'lleno', tamano = 'portada', ocupado = false, disabled = false, textoOcupado, ...atributos }: HTMLButtonAttributes & {
    children: Snippet; variante?: 'lleno' | 'suave' | 'discreto'; tamano?: 'portada' | 'fila'; ocupado?: boolean; textoOcupado?: string;
  } = $props();
</script>
<button {...atributos} type={atributos.type ?? 'button'} class="boton-pagina {variante} {tamano} {atributos.class ?? ''}" disabled={disabled || ocupado} aria-busy={ocupado}>
  {#if ocupado && textoOcupado}{textoOcupado}{:else}{@render children()}{/if}
</button>
<style>
  .boton-pagina { display:inline-flex; justify-content:center; align-items:center; gap:6px; height:auto; min-height:50px; padding:10px 26px; border:0; border-radius:25px; font:650 17px var(--sans); overflow-wrap:anywhere; }
  .fila { min-height:34px; padding:7px 15px; border-radius:17px; font-size:14px; font-weight:600; }
  .lleno { background:var(--hoy-lleno); color:var(--hoy-sobre-lleno); }
  .suave { background:var(--hoy-suave); color:var(--txt); }
  .discreto { background:transparent; color:var(--txt2); }
  .lleno:hover:not(:disabled) { background:var(--hoy-lleno-hover); }
  .suave:hover:not(:disabled), .discreto:hover:not(:disabled) { background:var(--hoy-suave-hover); }
  .boton-pagina:focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:3px; }
  .boton-pagina:disabled { opacity:.6; }
</style>
