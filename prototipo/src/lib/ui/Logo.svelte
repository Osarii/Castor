<script lang="ts">
  import panda from '$lib/assets/quimera-panda.png';
  import pandaRecortado from '$lib/assets/quimera-panda-recortado.png';
  let { recortado = false }: { recortado?: boolean } = $props();
</script>

<span class="logo">
  <img src={recortado ? pandaRecortado : panda} alt="" draggable="false" />
</span>

<style>
  .logo { display:block; width:100%; height:100%; }
  img { display:block; width:100%; height:100%; object-fit:contain; user-select:none; }
</style>
