<script lang="ts">
  import type { Snippet } from 'svelte';
  import { plegable } from '$lib/ui/transicion';
  let { children, discreta = false }: { children: Snippet; discreta?: boolean } = $props();
</script>

<details use:plegable class:discreta>
  <summary>{discreta ? 'Ayuda' : 'Cómo funciona'}</summary>
  <div class="explicacion">{@render children()}</div>
</details>

<style>
  details { padding:8px 16px; border:1px solid var(--linea); border-radius:12px; background:var(--panel); }
  summary { min-height:32px; align-content:center; cursor:default; font-weight:600; }
  .discreta { padding:0; border:0; background:none; }
  .discreta summary { width:fit-content; color:var(--txt2); font-size:var(--f-sec); }
  .discreta summary:hover { color:var(--txt); }
  .explicacion { display:grid; gap:8px; padding:6px 0 8px; color:var(--txt2); font-size:var(--f-sec); }
</style>
