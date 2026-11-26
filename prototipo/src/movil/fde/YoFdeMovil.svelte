<script lang="ts">
  import { onMount } from 'svelte';
  import { reiniciarEstadoFde } from '../estado/fde.svelte';
  import { estadoPermisoAlertas, pedirPermisoAlertas } from '../servicios/alertas';
  import { cerrarSesionMovil, sesion } from '../estado/sesion.svelte';

  let permiso = $state<'concedido' | 'denegado' | 'sin_pedir' | 'no_soportado' | null>(null);
  let pidiendo = $state(false);

  onMount(() => {
    void estadoPermisoAlertas().then((estado) => (permiso = estado)).catch(() => (permiso = 'no_soportado'));
  });

  async function activarAvisos() {
    if (pidiendo) return;
    pidiendo = true;
    try {
      await pedirPermisoAlertas();
      permiso = await estadoPermisoAlertas();
    } catch {
      permiso = 'no_soportado';
    } finally {
      pidiendo = false;
    }
  }

  async function salir() {
    reiniciarEstadoFde();
    await cerrarSesionMovil();
  }
</script>

<div class="yo-fde">
  <section class="movil-card">
    <span class="mono">Consultor FDE</span>
    <h1 class="movil-h1">{sesion.perfil?.nombre || 'Consultor'}</h1>
    <p class="movil-sub">{sesion.auth?.correo ?? ''}</p>
  </section>

  <section class="movil-card">
    <span class="mono">Cuenta</span>
    <div class="avisos-fila">
      <div>
        <strong>Avisos en el teléfono</strong>
        <small>
          {permiso === 'concedido' ? 'Activados' : permiso === 'denegado' ? 'Bloqueados en la configuración del teléfono' : permiso === 'no_soportado' ? 'No disponibles en este dispositivo' : 'Recibí avisos de Castor'}
        </small>
      </div>
      {#if permiso === 'sin_pedir'}
        <button type="button" class="activar" disabled={pidiendo} onclick={() => void activarAvisos()}>
          {pidiendo ? 'Activando…' : 'Activar'}
        </button>
      {/if}
    </div>
  </section>

  <section class="movil-card">
    <button type="button" class="btn-salir" onclick={() => void salir()}>
      Cerrar sesión
    </button>
  </section>
</div>

<style>
  .yo-fde { display: grid; gap: 12px; }
  .avisos-fila { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding-top: 10px; }
  .avisos-fila div { display: grid; gap: 3px; }
  .avisos-fila strong { font-size: 14px; }
  .avisos-fila small { color: var(--m-suave, var(--txt2)); font-size: 12px; }
  .activar { min-height: 44px; padding: 0 14px; border-radius: 99px; background: var(--m-acento, var(--pri)); color: var(--m-fondo, var(--sobre-pri)); font-weight: 600; }
  .activar:disabled { opacity: .55; }
  .btn-salir {
    width: 100%; min-height: 46px; border-radius: 13px;
    background: var(--rojof); color: var(--rojo);
    border: 1px solid color-mix(in srgb, var(--rojo) 40%, transparent); font-weight: 700; font-size: 14px;
  }
  :global([data-theme='dark']) .btn-salir { color: var(--rojo); border-color: color-mix(in srgb, var(--rojo) 40%, transparent); }
</style>
