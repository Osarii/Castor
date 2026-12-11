<script lang="ts">
  import PastillaCategoria from '$lib/ui/PastillaCategoria.svelte';
  import type { AreaFasePrevista } from '$lib/servicios/vistaFases';
  import { AREAS_FASE } from './planFasesModelo';
  let { area }: { area?: AreaFasePrevista | null } = $props();
</script>

{#if area && AREAS_FASE[area]}<PastillaCategoria texto={AREAS_FASE[area]} />{/if}
