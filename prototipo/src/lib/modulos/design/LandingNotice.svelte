<script lang="ts">
  let { path, disabled, open }: { path: string; disabled: boolean; open: () => void } = $props();
</script>

<span role="status">La dirección muestra un listado de directorios.</span>
<button {disabled} onclick={open}>Abrir {path}index.html</button>
