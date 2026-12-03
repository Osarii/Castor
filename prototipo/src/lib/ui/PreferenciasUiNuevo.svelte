<script lang="ts">
  import { onMount } from 'svelte';
  import BotonNuevo from './botones/BotonNuevo.svelte';
  import CentroNotificaciones from './notificaciones/CentroNotificaciones.svelte';
  import { estiloUiNuevo, iniciarEstiloUiNuevo, fijarEstiloUiNuevo } from './estiloNuevo.svelte';
  import { notificar } from './notificaciones/estado.svelte';
  let avisosDemo = $state(false);
  onMount(iniciarEstiloUiNuevo);
</script>

<section class="preferencias-ui" aria-label="Estilo visual nuevo">
  <h2>Estilo visual nuevo</h2>
  <label><input type="checkbox" checked={estiloUiNuevo.activo} onchange={e => fijarEstiloUiNuevo(e.currentTarget.checked)} /> Activar sombras y estados nuevos en los controles de las opciones añadidas</label>
  <BotonNuevo variante="secundario" onclick={() => { avisosDemo = true; notificar('informacion', 'Las notificaciones nuevas se apilan y se pueden cerrar.', 3500); }}>Vista previa de notificación</BotonNuevo>
  {#if avisosDemo}<CentroNotificaciones />{/if}
</section>

<style>
  .preferencias-ui{display:grid;gap:10px;padding:16px 8px}.preferencias-ui h2{margin:0;font-size:1rem}.preferencias-ui label{display:flex;align-items:center;gap:8px}.preferencias-ui input{width:16px;height:16px}
</style>
