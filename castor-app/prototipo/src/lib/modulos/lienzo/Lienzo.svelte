<script lang="ts">
  import { SvelteFlowProvider } from '@xyflow/svelte';
  import Flujo from './Flujo.svelte';
</script>

<!-- El proveedor permite usar useSvelteFlow() dentro de Flujo -->
<SvelteFlowProvider>
  <Flujo />
</SvelteFlowProvider>
