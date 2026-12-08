<script lang="ts">
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import ComoFunciona from '$lib/ui/pagina/ComoFunciona.svelte';
  import { onMount } from 'svelte';
  import FilaAjuste from '$lib/modulos/ajustes/FilaAjuste.svelte';
  import CentroNotificaciones from './notificaciones/CentroNotificaciones.svelte';
  import { estiloUiNuevo, iniciarEstiloUiNuevo, fijarEstiloUiNuevo } from './estiloNuevo.svelte';
  import { notificar } from './notificaciones/estado.svelte';
  let avisosDemo = $state(false);
  onMount(iniciarEstiloUiNuevo);
</script>

<Tarjeta titulo="Apariencia">
  <FilaAjuste titulo="Estilo visual adicional" descripcion="Sombras y estados en los controles compatibles.">
    {#snippet control(id, ayuda)}
      <input {id} aria-describedby={ayuda} type="checkbox" role="switch" checked={estiloUiNuevo.activo} onchange={e => fijarEstiloUiNuevo(e.currentTarget.checked)} />
    {/snippet}
  </FilaAjuste>
  <FilaAjuste titulo="Notificaciones">
    {#snippet control(id)}
      <button {id} class="control-vista" onclick={() => { avisosDemo = true; notificar('informacion', 'Las notificaciones nuevas se apilan y se pueden cerrar.', 3500); }}>Vista previa de notificación</button>
    {/snippet}
  </FilaAjuste>
  {#if avisosDemo}<CentroNotificaciones />{/if}
</Tarjeta>
<ComoFunciona><p>La preferencia se guarda en este equipo. Puedes cambiarla en cualquier momento.</p></ComoFunciona>
