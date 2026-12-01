<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import Correo from '$lib/modulos/ajustes/Correo.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { borrarAudioEmpresario, reiniciarEstadoEmpresario } from '../estado/empresario.svelte';
  import { cerrarSesionMovil, sesion } from '../estado/sesion.svelte';
  import { actualizacion } from '../servicios/actualizaciones.svelte';

  let avisoBorrado = $state<string | null>(null);

  async function limpiarAudio() {
    const ok = await borrarAudioEmpresario();
    if (ok) avisoBorrado = 'Tu audio pendiente fue borrado.';
  }

  async function salir() {
    reiniciarEstadoEmpresario();
    await cerrarSesionMovil();
  }
</script>

<div transition:suave|global={{ soloOpacidad:true }} class="yo-emp">
  <section class="movil-card">
    <span class="mono">Cuenta de empresario</span>
    <h1 class="movil-h1">{sesion.perfil?.nombre || 'Empresario'}</h1>
    <p class="movil-sub">
      {sesion.perfil?.negocio || 'Tu negocio'}
      {#if sesion.auth?.correo} · {sesion.auth.correo}{/if}
    </p>
    {#if actualizacion.instalada}<p class="movil-sub">Versión instalada: {actualizacion.instalada}</p>{/if}
  </section>

  <Correo alSalir={salir} />

  <section class="movil-card">
    <span class="mono">Privacidad en claro</span>
    <div class="movil-priv" style="margin: 8px 0 10px">
      <Icono nombre="candado" />
      <strong>Sin analíticas. Tu audio no se comparte.</strong>
    </div>
    <ul class="puntos">
      <li><strong>Qué se guarda:</strong> tus trabajos, su línea de tiempo y los audios privados que subas.</li>
      <li><strong>Qué se comparte:</strong> nada sin tu permiso; solo el resumen que confirmes enviar.</li>
      <li><strong>Cómo borrar:</strong> puedes borrar tu audio en cualquier momento desde tu cuenta.</li>
    </ul>

    <button type="button" class="movil-sec" style="margin-top:12px" onclick={() => void limpiarAudio()}>
      Borrar mi audio guardado
    </button>
    {#if avisoBorrado}
      <p class="ok-txt" role="status">{avisoBorrado}</p>
    {/if}
  </section>

</div>

<style>
  .yo-emp { display: grid; gap: 12px; }
  .puntos {
    margin: 0;
    padding-left: 18px;
    display: grid;
    gap: 6px;
    font-size: 0.84375rem;
    color: var(--txt2);
    line-height: 1.45;
  }
  .ok-txt {
    margin: 10px 0 0;
    padding: 10px 12px;
    border-radius: 11px;
    background: var(--prif);
    color: var(--pri-t);
    font-size: 0.8125rem;
    text-align: center;
  }

</style>
