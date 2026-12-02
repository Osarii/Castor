<script lang="ts">
  import { UMBRAL_CASO } from '$lib/servicios';
  import Icono from '$lib/ui/Icono.svelte';

  let { consulta }: { consulta: string } = $props();
  const umbral = UMBRAL_CASO.toFixed(2).replace('.', ',');
</script>

<!-- Estado «No encontramos un caso parecido»: no es un error, es terreno nuevo -->
<div class="vacio">
  <span class="ring"><Icono nombre="buscar" /></span>
  <div>
    <h2>No encontramos un caso parecido</h2>
    <p>Ningún caso de tu biblioteca supera la similitud mínima ({umbral}) para <q>{consulta}</q>. Es terreno nuevo: cuando lo resuelvas, guárdalo y Quimera lo tendrá para la próxima.</p>
    <button class="btn btn-pri"><Icono nombre="mas" />Crear caso nuevo</button>
  </div>
</div>

<style>
  .vacio { border-radius: 22px; border: 1.5px dashed var(--linea2); padding: 36px; display: grid; grid-template-columns: auto 1fr; gap: 28px; align-items: center; animation: entra var(--t-medio) var(--e-out); }
  .ring { width: 92px; height: 92px; border-radius: 50%; border: 1.5px dashed var(--txt3); display: grid; place-items: center; color: var(--txt3); }
  .ring :global(.ic) { width: 30px; height: 30px; }
  h2 { font-size: 1.75rem; font-weight: 700; letter-spacing: -0.03em; }
  p { color: var(--txt2); margin: 8px 0 16px; max-width: 58ch; font-size: 0.90625rem; }
  q { color: var(--txt); }
</style>
