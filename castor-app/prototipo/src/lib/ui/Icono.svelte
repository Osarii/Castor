<script lang="ts">
  import { iconos, type NombreIcono } from '$lib/iconos';

  let { nombre, clase = '' }: { nombre: NombreIcono; clase?: string } = $props();
</script>

<svg class="ic {clase}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6"
  stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">{@html iconos[nombre]}</svg>
