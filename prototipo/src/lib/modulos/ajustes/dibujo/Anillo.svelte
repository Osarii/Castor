<script lang="ts">
  import { anillo } from './piezas';
  let { cx, cy, radio }: { cx: number; cy: number; radio: number } = $props();
</script>
{#each anillo(cx, cy, radio) as marca, i (i)}<path d={marca.d} class:mayor={marca.mayor} />{/each}
<style>
  path { stroke:var(--aj-hilo); stroke-width:1.6; }
  .mayor { stroke:var(--txt2); }
</style>
