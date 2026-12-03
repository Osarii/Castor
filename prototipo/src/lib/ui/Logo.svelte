<script lang="ts">
  import logoOscuro from '$lib/assets/quimera-logo-oscuro.png';
  import logoClaro from '$lib/assets/quimera-logo-claro.png';
</script>

<span class="logo">
  <img class="oscuro" src={logoOscuro} alt="" draggable="false" />
  <img class="claro" src={logoClaro} alt="" draggable="false" />
</span>

<style>
  .logo { display:block; width:100%; height:100%; overflow:hidden; border-radius:16%; }
  img { display:block; width:100%; height:100%; object-fit:contain; border-radius:inherit; user-select:none; }
  .claro { display:none; }
  :global(html[data-theme='light']) .oscuro { display:none; }
  :global(html[data-theme='light']) .claro { display:block; }
</style>
