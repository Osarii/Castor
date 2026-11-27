<script lang="ts">
  import { onMount } from 'svelte';
  import { leerNotas, guardarNotas } from './notasModelo';
  let contenido = $state('');
  let error = $state(false);
  onMount(() => { contenido = leerNotas(); });
  function actualizar(valor: string) { contenido = valor; error = !guardarNotas(valor); }
</script>
<section class="notas" aria-label="Notas rápidas">
  <h2>Notas rápidas</h2>
  <p>Solo en este dispositivo. Se guardan al escribir.</p>
  <label for="notas-rapidas">Apuntes</label>
  <textarea id="notas-rapidas" value={contenido} oninput={(e) => actualizar(e.currentTarget.value)} placeholder="Escribe aquí tus apuntes…"></textarea>
  {#if error}<p role="alert">No se pudieron guardar las notas en este dispositivo.</p>{/if}
</section>
<style>
  .notas{height:100%;min-height:320px;display:flex;flex-direction:column;gap:8px;color:var(--txt)}h2,p{margin:0}h2{font-size:1.25rem}p,label{font-size:var(--f-sec);color:var(--txt2)}textarea{flex:1;min-height:180px;width:100%;padding:12px;resize:vertical;border:1px solid var(--linea2);border-radius:var(--r-control);background:var(--campo);color:var(--txt);font:inherit;user-select:text}textarea:focus-visible{outline:2px solid var(--focus-line)}
</style>
