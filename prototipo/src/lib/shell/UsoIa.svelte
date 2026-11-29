<script lang="ts">
  import { abrirPanel } from './escritorio.svelte';
  import IconoIa from '$lib/ui/IconoIa.svelte';
  const proveedores = ['codex', 'claude', 'antigravity'] as const;
</script>

<button class="isla" title="Cuotas por cuenta" aria-label="Ver cuotas por cuenta de IA" onclick={() => abrirPanel('cuotas')}>
  <span class="titulo-isla">IA</span>
  {#each proveedores as proveedor}
    <span class="resumen"><IconoIa {proveedor} tamano={16} /></span>
  {/each}
  <span>Cuotas</span>
</button>

<style>
  .isla{display:flex;flex-wrap:wrap;align-items:center;justify-content:center;gap:6px;min-width:0;min-height:2.75rem;padding:8px;border:1px solid var(--linea2);border-radius:var(--r-control);background:var(--panel);color:var(--txt);font-size:var(--f-sec)}
  .isla:hover,.isla:focus-visible{background:var(--hover)}
  .titulo-isla{font-size:var(--f-sec);font-weight:700;color:var(--txt2);padding:0 3px}
  .resumen{display:flex;align-items:center;gap:4px;padding:2px 4px;font-variant-numeric:tabular-nums;white-space:nowrap}
</style>
