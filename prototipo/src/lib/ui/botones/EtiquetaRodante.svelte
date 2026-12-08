<script lang="ts">
  import type { Snippet } from 'svelte';
  let { children }: { children: Snippet } = $props();
</script>

<span data-relleno aria-hidden="true"></span>
<span class="mascara-rodante">
  <span data-etiqueta-rodante>{@render children()}</span>
  <span data-etiqueta-rodante aria-hidden="true">{@render children()}</span>
</span>
