<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { NombreIcono } from '$lib/iconos';
  import Icono from './Icono.svelte';

  let { titulo, detalle, tipo = 'vacio', icono, children }: {
    titulo: string;
    detalle?: string;
    tipo?: 'vacio' | 'cargando' | 'error';
    icono?: NombreIcono;
    children?: Snippet;
  } = $props();
</script>

<div class="estado-panel" class:error={tipo === 'error'}>
  <div class="mensaje" role={tipo === 'error' ? 'alert' : 'status'}>
    <span class="simbolo" aria-hidden="true">
      <Icono nombre={icono ?? (tipo === 'error' ? 'alerta' : tipo === 'cargando' ? 'girando' : 'panel')} />
    </span>
    <div>
      <strong>{titulo}</strong>
      {#if detalle}<p>{detalle}</p>{/if}
    </div>
  </div>
  {#if children}<div class="recuperacion">{@render children()}</div>{/if}
</div>

<style>
  .estado-panel { display: grid; gap: var(--s2); padding: var(--s3); border: 1px solid var(--linea); border-radius: var(--r-md); min-width: 0; background: var(--panel); }
  .mensaje { display: flex; align-items: baseline; gap: var(--s2); min-width: 0; overflow-wrap: anywhere; }
  .simbolo { display: inline-flex; align-self: start; padding-top: 2px; flex: none; color: var(--txt2); }
  .simbolo :global(.ic) { width: 16px; height: 16px; }
  strong { font-size: var(--f-base); }
  p { margin: var(--s1) 0 0; color: var(--txt2); max-width: 65ch; }
  .error .simbolo { color: var(--rojo); }
  .recuperacion { display: flex; flex-wrap: wrap; gap: var(--s2); padding-inline-start: var(--s5); }
</style>
