<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import SelectorPermisos from './SelectorPermisos.svelte';
  import { leerModoPredeterminado, guardarModoPredeterminado } from './servicio';
  import { NOMBRES, type ModoPermisos } from './modelo';
  let modo = $state(leerModoPredeterminado());
  let error = $state('');
  function guardar(valor: ModoPermisos) {
    try { guardarModoPredeterminado(valor); modo = valor; error = ''; }
    catch { error = 'No se pudo guardar el modo. Revisa el almacenamiento de la aplicación e inténtalo de nuevo.'; }
  }
</script>
<section aria-label="Permisos predeterminados de las IAs">
  <h2>Permisos para tareas nuevas · {NOMBRES[modo]}</h2>
  <SelectorPermisos valor={modo} alCambiar={guardar} />
  <p>Las tareas guardadas conservan su política. Puedes cambiarla desde su resumen cuando estén en pausa y sin entregas.</p>
  {#if error}<p transition:suave|global role="alert">{error}</p>{/if}
</section>
<style>
  section { padding:16px 8px; display:grid; gap:12px; }
  h2 { margin:0; font-size:1rem; }
  p { margin:0; font-size:0.8125rem; line-height:1.5; color:var(--txt2); }
  [role="alert"] { color:var(--rojo); }
</style>
