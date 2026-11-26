<script lang="ts">
  import { ir } from '$lib/estado';
  import type { Reunion } from '$lib/tipos';

  let { reuniones }: { reuniones: Reunion[] } = $props();
  // La sesión en marcha, o la más reciente que llegó del servidor. No hay agenda inventada.
  const sesion = $derived(reuniones.find((r) => r.ahora) ?? reuniones[0] ?? null);
</script>

<div class="blq prox">
  {#if sesion}
    <div class="reloj">{sesion.hora}<small>{sesion.cuando}</small></div>
    <div>
      <h2>{sesion.cliente}</h2>
      <p>{sesion.detalle}</p>
      <div class="acc">
        <button class="btn claro" onclick={() => ir('transcripciones')}>Ver transcripción</button>
      </div>
    </div>
  {:else}
    <div class="vacio">
      <h2>Sin sesiones todavía</h2>
      <p>Cuando el bot de reuniones envíe una llamada transcrita, la verás aquí.</p>
    </div>
  {/if}
</div>

<style>
  .prox { grid-column: span 7; display: grid; grid-template-columns: auto 1fr; gap: 24px; background: var(--panel); border: 1px solid var(--linea); border-radius: 12px; color: var(--txt); }
  .reloj { font: 700 3.5rem/0.9 var(--sans); letter-spacing: -0.05em; font-variant-numeric: tabular-nums; color: var(--pri); }
  .reloj small { display: block; font: 500 0.75rem var(--mono); letter-spacing: 0.06em; color: var(--txt2); margin-top: 12px; }
  h2 { font-size: 1.375rem; color: var(--txt); }
  p { margin: 4px 0 14px; color: var(--txt2); }
  .acc { display: flex; gap: 8px; }
  .claro { background: var(--campo); color: var(--txt); border: 1px solid var(--linea2); }
  .claro:hover { background: var(--hover); }
</style>
