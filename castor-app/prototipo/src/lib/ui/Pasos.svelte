<script lang="ts">
  export type ItemPaso = { id: string; etiqueta: string };

  let {
    items,
    actual,
    etiqueta = 'Progreso del flujo',
  }: {
    items: readonly ItemPaso[];
    actual: string;
    etiqueta?: string;
  } = $props();

  const indiceActual = $derived(Math.max(0, items.findIndex((p) => p.id === actual)));
</script>

<ol class="pasos" aria-label={etiqueta}>
  {#each items as item, i (item.id)}
    <li
      class="paso"
      class:hecho={i < indiceActual}
      class:act={i === indiceActual}
      aria-current={i === indiceActual ? 'step' : undefined}
    >
      <span class="n" aria-hidden="true">{i < indiceActual ? '✓' : i + 1}</span>
      <span class="lbl">{item.etiqueta}</span>
    </li>
  {/each}
</ol>

<style>
  .pasos {
    display: flex;
    align-items: center;
    list-style: none;
    padding: 0;
    margin: 0;
  }
  .paso {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--tx-3);
    font-size: 12.5px;
    min-width: 0;
  }
  .n {
    width: 26px;
    height: 26px;
    border-radius: 50%;
    display: grid;
    place-items: center;
    background: var(--bloque-2);
    font-weight: 600;
    font-size: 12px;
    flex: none;
  }
  .lbl { white-space: nowrap; }
  .paso.act { color: var(--tx); font-weight: 600; }
  .paso.act .n {
    box-shadow: 0 0 0 2.5px var(--lima);
    background: var(--bloque);
    color: var(--tx);
  }
  .paso.hecho .n { background: var(--lima); color: var(--ac-on); }
  .paso + .paso::before {
    content: '';
    width: 18px;
    height: 2px;
    background: var(--line-2);
    margin: 0 6px;
    flex: none;
  }
  .paso.hecho + .paso::before,
  .paso.act::before { background: var(--lima); }

  @media (max-width: 640px) {
    .lbl { display: none; }
    .paso.act .lbl { display: inline; }
    .paso + .paso::before { width: 12px; }
  }
</style>
