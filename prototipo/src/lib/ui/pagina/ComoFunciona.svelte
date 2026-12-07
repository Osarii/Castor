<script lang="ts">
  import type { Snippet } from 'svelte';
  import { plegable } from '$lib/ui/transicion';
  let { children }: { children: Snippet } = $props();
</script>

<details use:plegable>
  <summary>Cómo funciona</summary>
  <div class="explicacion">{@render children()}</div>
</details>

<style>
  details { padding:8px 16px; border:1px solid var(--linea); border-radius:12px; background:var(--panel); }
  summary { min-height:32px; align-content:center; cursor:default; font-weight:600; }
  .explicacion { display:grid; gap:8px; padding:6px 0 8px; color:var(--txt2); font-size:var(--f-sec); }
</style>
