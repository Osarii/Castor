<script lang="ts">
  let { alt = 'Quimera', sobreOscuro = false }: { alt?: string; sobreOscuro?: boolean } = $props();
  const marca = `${import.meta.env.BASE_URL}marca/`;
</script>

<span class="logo" class:sobre-oscuro={sobreOscuro}>
  <img class="fondo-oscuro" src={`${marca}quimera-logo-claro.svg`} {alt} draggable="false" />
  <img class="fondo-claro" src={`${marca}quimera-logo.svg`} {alt} draggable="false" />
</span>

<style>
  .logo { display:block; width:100%; height:100%; }
  img { display:block; width:100%; height:100%; object-fit:contain; user-select:none; }
  .fondo-claro { display:none; }
  :global(html[data-theme='light']) .logo:not(.sobre-oscuro) .fondo-oscuro { display:none; }
  :global(html[data-theme='light']) .logo:not(.sobre-oscuro) .fondo-claro { display:block; }
</style>
