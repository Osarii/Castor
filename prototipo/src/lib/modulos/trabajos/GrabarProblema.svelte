<script lang="ts">
  import { irVistaTrabajos } from '$lib/estado';
  import Grabador from '$lib/ui/Grabador.svelte';

  let grabado = $state(false);
</script>

<div class="trab-hoja centro">
  <span class="mono">Empresario</span>
  <h2 class="trab-h2">Cuéntanos tu problema</h2>
  <p class="trab-guia">Habla como a un colega. Castor convierte tu audio en un resumen claro.</p>

  <Grabador onterminar={() => { grabado = true; }} />

  <button type="button" class="trab-link" onclick={() => irVistaTrabajos('resumen')}>
    {grabado ? 'Siguiente: revisar resumen' : 'Siguiente: ver resumen de ejemplo'}
  </button>
</div>
