<script lang="ts">
  let { path, disabled, open }: { path: string; disabled: boolean; open: () => void } = $props();
</script>

<span role="status">Esta dirección muestra una lista de archivos.</span>
<button title={`${path}index.html`} {disabled} onclick={open}>Abrir la página</button>
