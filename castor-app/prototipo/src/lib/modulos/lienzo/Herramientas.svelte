<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';

  let { zoom, onalejar, onacercar, onencuadrar }: {
    zoom: number; onalejar: () => void; onacercar: () => void; onencuadrar: () => void;
  } = $props();
</script>

<div class="herr isla">
  <button class="btn-ic activo" aria-label="Seleccionar"><Icono nombre="cursor" /></button>
  <button class="btn-ic" aria-label="Mover"><Icono nombre="mano" /></button>
  <button class="btn-ic" aria-label="Nuevo nodo"><Icono nombre="nodo" /></button>
  <span class="sep"></span>
  <button class="btn-ic" aria-label="Alejar" onclick={onalejar}><Icono nombre="menos" /></button>
  <span class="zoom mono">{zoom} %</span>
  <button class="btn-ic" aria-label="Acercar" onclick={onacercar}><Icono nombre="mas" /></button>
  <button class="btn-ic" aria-label="Encuadrar" onclick={onencuadrar}><Icono nombre="ajustar" /></button>
</div>

<style>
  .herr {
    position: absolute; left: 50%; bottom: 14px; transform: translateX(calc(-50% + 131px)); z-index: 5;
    display: flex; gap: 2px; padding: 5px; border-radius: 15px;
  }
  .activo { background: var(--bloque-2); color: var(--tx); }
  .sep { width: 1px; background: var(--line-2); margin: 6px 4px; }
  .zoom { width: 48px; display: grid; place-items: center; color: var(--tx-2); }
</style>
