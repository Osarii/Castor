<script lang="ts">
  import { ir } from '$lib/estado';
  import Icono from '$lib/ui/Icono.svelte';
</script>

<div class="blq prox">
  <div class="reloj">25<small>MINUTOS · 10:30</small></div>
  <div>
    <h2>Ferretería El Roble</h2>
    <p>Revisión de requisitos con don Luis y Ana</p>
    <ul>
      <li>Aclarar: ¿el Excel se actualiza el viernes o el miércoles?</li>
      <li>¿Quién decide qué se pide al proveedor?</li>
    </ul>
    <div class="acc">
      <button class="btn btn-pri"><Icono nombre="video" />Unirse</button>
      <button class="btn claro" onclick={() => ir('transcripciones')}>Repasar la última llamada</button>
    </div>
  </div>
</div>

<style>
  .prox { grid-column: span 7; display: grid; grid-template-columns: auto 1fr; gap: 24px; background: var(--destacado); color: var(--destacado-tx); box-shadow: var(--sombra-blq); }
  .reloj { font: 700 76px/0.9 var(--sans); letter-spacing: -0.05em; font-variant-numeric: tabular-nums; }
  .reloj small { display: block; font: 500 12px var(--mono); letter-spacing: 0.06em; color: var(--destacado-2); margin-top: 12px; }
  h2 { font-size: 22px; color: #fff; }
  p { margin: 4px 0 14px; color: #c7d8c9; }
  ul { list-style: none; margin: 0 0 16px; padding: 0; display: grid; gap: 6px; }
  li { display: flex; gap: 8px; color: #dce8d8; }
  li::before { content: ''; width: 6px; height: 6px; border-radius: 2px; background: var(--lima); margin-top: 7px; flex: none; }
  .acc { display: flex; gap: 8px; }
  .claro { background: rgba(255, 255, 255, 0.1); color: #fff; }
  .claro:hover { background: rgba(255, 255, 255, 0.16); }
</style>
