<script>
  import { tick } from 'svelte';
  import { useSvelteFlow } from '@xyflow/svelte';
  let { identity } = $props();
  const flow = useSvelteFlow();
  $effect(() => {
    identity;
    let cancelled = false;
    tick().then(() => { if (!cancelled) flow.fitView({ duration: matchMedia('(prefers-reduced-motion: reduce)').matches ? 0 : 220, padding: 0.3, maxZoom: 1 }); });
    return () => { cancelled = true; };
  });
</script>
