<script lang="ts">
  import Navegador from '$lib/modulos/internet/Navegador.svelte';
  let { visible = true }: { visible?: boolean } = $props();
</script>

<Navegador {visible} />
