<script lang="ts">
  let { url, ajuste, atenuacion }: { url: string; ajuste: string; atenuacion: number } = $props();
</script>

<div class="imagen-fondo" class:contener={ajuste === 'contener'} class:centrar={ajuste === 'centrar'}
  style:--imagen={`url(${JSON.stringify(url)})`} style:--atenuacion={`${atenuacion}%`} aria-hidden="true"></div>

<style>
  .imagen-fondo { position:absolute; inset:0; --tinte:color-mix(in srgb,var(--bg) var(--atenuacion),transparent); background-image:linear-gradient(var(--tinte),var(--tinte)),var(--imagen); background-size:100% 100%,cover; background-position:center; background-repeat:no-repeat; }
  .contener { background-size:100% 100%,contain; }
  .centrar { background-size:100% 100%,auto; }
  :global(:root[data-theme='light']) .imagen-fondo, :global(:root[data-tema='claro']) .imagen-fondo { --tinte:transparent; }
</style>
