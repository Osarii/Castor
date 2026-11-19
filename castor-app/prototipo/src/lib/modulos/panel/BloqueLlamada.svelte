<script lang="ts">
  import Ondas from '$lib/ui/Ondas.svelte';
</script>

<div class="blq llamada">
  <div class="blq-cab"><h2>Última llamada · Ferretería El Roble</h2><span class="mono">16 NOV · 42 MIN</span></div>
  <div class="pistas">
    <div class="p"><span class="mono">FDE</span><Ondas pista="fde" semilla={7} /></div>
    <div class="p"><span class="mono">EMPRESARIO</span><Ondas pista="emp" semilla={13} /></div>
  </div>
  <div class="choque">
    <div class="q"><span class="mono">03:12</span>«…un Excel que actualiza don Luis cada viernes.»</div>
    <span class="vs mono" aria-label="contradice">≠</span>
    <div class="q"><span class="mono">14:40</span>«El Excel lo actualizamos los miércoles…»</div>
  </div>
</div>

<style>
  .llamada { grid-column: span 7; }
  .pistas { display: grid; gap: 8px; margin-bottom: 14px; }
  .p { display: grid; grid-template-columns: 90px 1fr; gap: 10px; align-items: center; }
  .p .mono { color: var(--tx-3); letter-spacing: 0.04em; }
  .choque { display: grid; grid-template-columns: 1fr auto 1fr; gap: 10px; align-items: center; }
  .q { background: var(--bloque-2); border-radius: 12px; padding: 10px 12px; font-size: 13px; color: var(--tx-2); }
  .q .mono { display: block; color: var(--ambar); margin-bottom: 4px; }
  .vs { font-size: 13px; font-weight: 700; color: var(--ambar); }
</style>
