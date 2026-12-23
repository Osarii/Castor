<script lang="ts">
  import { contieneTextoInvisible } from './motor/control';
  import type { ArchivoResuelto } from './motor/modelo';
  let { accion }: { accion: ArchivoResuelto } = $props();
</script>
<h3>{accion.anterior === null ? 'Crear archivo' : 'Reemplazar archivo'}</h3>
<p class="seleccionable">{accion.destino}</p>
{#if accion.anterior !== null}
  <p>Contenido actual</p>
  <pre class="seleccionable">{accion.anterior}</pre>
{/if}
<p>Contenido nuevo</p>
{#if contieneTextoInvisible(accion.contenido)}
  <p class="auto-error" role="alert">Hay caracteres invisibles o que cambian el orden del texto. Revisá el contenido antes de aprobar.</p>
{/if}
<pre class="seleccionable">{accion.contenido}</pre>
<style>
  h3,p { margin:0; overflow-wrap:anywhere; }
  pre { margin:0; white-space:pre-wrap; overflow-wrap:anywhere; user-select:text; min-width:0; }
</style>
