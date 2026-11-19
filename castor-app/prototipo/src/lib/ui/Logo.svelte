<script lang="ts">
  // Logos de marca recortados de marca/modo-claro-oscuro.png (fondo transparente).
  // Se cargan los dos y el CSS muestra el del tema activo: el cambio es instantáneo.
  import claro from '$lib/assets/logo-claro.png';
  import oscuro from '$lib/assets/logo-oscuro.png';
</script>

<span class="logo">
  <img class="claro" src={claro} alt="" draggable="false" />
  <img class="oscuro" src={oscuro} alt="" draggable="false" />
</span>

<style>
  .logo { position: relative; display: block; width: 100%; height: 100%; }
  img { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: contain; user-select: none; }
  .oscuro { display: none; }
  :global([data-theme='dark']) .claro { display: none; }
  :global([data-theme='dark']) .oscuro { display: block; }
</style>
