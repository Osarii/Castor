<script lang="ts">
  import type { AreaFasePrevista } from '$lib/servicios/vistaFases';
  import { AREAS_FASE } from './planFasesModelo';
  let { area }: { area?: AreaFasePrevista | null } = $props();
</script>

{#if area && AREAS_FASE[area]}<span data-area={area}>{AREAS_FASE[area]}</span>{/if}

<style>
  span { display: inline-block; margin-inline: 6px; padding: 2px 7px; border-radius: 20px; font-size: .6875rem; font-weight: 650; color: var(--txt); background: var(--hover); }
  [data-area="frontend"] { background: var(--prif); color: var(--pri-t); }
  [data-area="backend"] { background: color-mix(in srgb, #3984da 20%, var(--panel)); }
  [data-area="integracion"] { background: color-mix(in srgb, #9560d5 24%, var(--panel)); }
  [data-area="pruebas"] { background: color-mix(in srgb, #2f9e64 20%, var(--panel)); }
</style>
