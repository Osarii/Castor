<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  import { estaEnLinea } from '$lib/estado/conexion.svelte';
  import { desvincularDispositivoFde, fde, reiniciarEstadoFde } from '../estado/fde.svelte';
  import { cerrarSesionMovil, sesion } from '../estado/sesion.svelte';
  import { estadoPermisoAlertas, pedirPermisoAlertas, type PermisoAlertas } from '../servicios/alertas';
  import { actualizacion } from '../servicios/actualizaciones.svelte';

  let permiso = $state<PermisoAlertas>('no_soportado');
  let confirmandoId = $state<string | null>(null);
  let desvinculandoId = $state<string | null>(null);
  const enLinea = $derived(estaEnLinea());
  $effect(() => {
    void estadoPermisoAlertas().then((p) => (permiso = p));
  });

  async function activarAvisos() {
    await pedirPermisoAlertas();
    permiso = await estadoPermisoAlertas();
  }

  async function salir() {
    reiniciarEstadoFde();
    await cerrarSesionMovil();
  }

  async function desvincular(id: string) {
    if (!enLinea || desvinculandoId) return;
    desvinculandoId = id;
    const ok = await desvincularDispositivoFde(id);
    desvinculandoId = null;
    if (ok) confirmandoId = null;
  }
</script>

<div class="yo-fde">
  <section class="movil-card perfil-card">
    <span class="mono">Consultor FDE</span>
    <h1 class="movil-h1">{sesion.perfil?.nombre || 'Consultor'}</h1>
    <p class="movil-sub">{sesion.auth?.correo ?? ''}</p>
    {#if actualizacion.instalada}<p class="movil-sub">Versión instalada: {actualizacion.instalada}</p>{/if}
  </section>

  <section class="movil-card">
    <div class="cab-eq">
      <div>
        <span class="mono">Control remoto</span>
        <h2>Dispositivos vinculados</h2>
      </div>
      <span class="mono">{fde.dispositivos.length}</span>
    </div>

    <p class="movil-sub">Equipos vinculados a tu cuenta. El estado en línea de cada equipo no está disponible.</p>
    {#if fde.cargando}
      <p class="movil-sub" style="margin-top:6px">Cargando dispositivos…</p>
    {:else if fde.error && fde.dispositivos.length === 0}
      <p class="movil-sub" style="margin-top:6px">No se pudo cargar la lista de dispositivos.</p>
    {:else if fde.dispositivos.length === 0}
      <p class="movil-sub" style="margin-top:6px">
        Aún no tienes dispositivos vinculados en tu cuenta.
      </p>
    {:else}
      <ul class="equipos">
        {#each fde.dispositivos as d (d.id)}
          <li>
            <div class="eq-txt">
              <strong>{d.nombre}</strong>
              <small>Vinculado el {new Date(d.vinculado).toLocaleDateString('es')}</small>
            </div>
            {#if confirmandoId === d.id}
              <div class="eq-acciones">
                <button type="button" class="btn-desv" disabled={!enLinea || desvinculandoId !== null} onclick={() => void desvincular(d.id)}>
                  {desvinculandoId === d.id ? 'Desvinculando…' : 'Confirmar'}
                </button>
                <button type="button" class="btn-cancelar" disabled={desvinculandoId !== null} onclick={() => (confirmandoId = null)}>Cancelar</button>
              </div>
            {:else}
              <button type="button" class="btn-desv" disabled={!enLinea} onclick={() => (confirmandoId = d.id)}>Desvincular</button>
            {/if}
          </li>
        {/each}
      </ul>
    {/if}

    <p class="movil-sub" style="margin-top:12px">Para vincular este teléfono, escanea desde él el código QR generado en el escritorio.</p>
  </section>

  {#if permiso !== 'no_soportado'}
    <section class="movil-card">
      <span class="mono">Avisos en el teléfono</span>
      {#if permiso === 'concedido'}
        <p class="movil-sub">Activados: te avisamos cuando un agente necesite tu respuesta.</p>
      {:else if permiso === 'denegado'}
        <p class="movil-sub">Bloqueados. Activalos en los ajustes de Android para Quimera.</p>
      {:else}
        <p class="movil-sub">Recibí una alerta cuando un agente necesite tu respuesta.</p>
        <button type="button" class="movil-sec" style="margin-top:10px" onclick={() => void activarAvisos()}>
          Activar avisos
        </button>
      {/if}
    </section>
  {/if}

  <section class="movil-card">
    <span class="mono">Privacidad en claro</span>
    <div class="movil-priv" style="margin: 8px 0 10px">
      <Icono nombre="candado" />
      <strong>Sin analíticas. Tu audio no se comparte.</strong>
    </div>
    <ul class="puntos">
      <li><strong>Qué se guarda:</strong> tus trabajos, línea de tiempo, avisos y dispositivos en tu cuenta.</li>
      <li><strong>Qué se comparte:</strong> nada sin tu permiso; el dictado por voz corre en el navegador.</li>
      <li><strong>Cómo salir:</strong> puedes desvincular equipos o cerrar sesión cuando quieras.</li>
    </ul>
  </section>

  <section class="movil-card">
    <button type="button" class="btn-salir" onclick={() => void salir()}>
      Cerrar sesión
    </button>
  </section>
</div>

<style>
  .yo-fde { display: grid; gap: 12px; }
  .perfil-card { border-top: 3px solid var(--pri); }
  .cab-eq { display: flex; justify-content: space-between; align-items: baseline; }
  .cab-eq h2 { margin: 2px 0 0; font-size: 1.03125rem; }
  .equipos { list-style: none; padding: 0; margin: 10px 0 0; display: grid; gap: 8px; }
  .equipos li {
    display: flex; align-items: center; justify-content: space-between; gap: 10px;
    padding: 10px 12px; border-radius: 13px; background: var(--panel-2); border: 1px solid var(--linea);
  }
  .eq-txt { display: grid; min-width: 0; }
  .eq-txt strong { font-size: 0.875rem; }
  .eq-txt small { font-size: 0.75rem; color: var(--txt3); }
  .btn-desv {
    min-height: 44px; padding: 0 12px; border-radius: 10px;
    background: var(--rojof); color: var(--rojo); font-size: 0.78125rem; font-weight: 600;
  }
  .btn-desv:disabled, .btn-cancelar:disabled { opacity: .55; }
  .eq-acciones { display: grid; gap: 4px; }
  .btn-cancelar { min-height: 44px; color: var(--txt2); text-decoration: underline; }
  :global([data-theme='dark']) .btn-desv { color: var(--rojo); }
  .puntos { margin: 0; padding-left: 18px; display: grid; gap: 6px; font-size: 0.84375rem; color: var(--txt2); }
  .btn-salir {
    width: 100%; min-height: 46px; border-radius: 13px;
    background: var(--rojof); color: var(--rojo);
    border: 1px solid color-mix(in srgb, var(--rojo) 40%, transparent); font-weight: 700; font-size: 0.875rem;
  }
  :global([data-theme='dark']) .btn-salir { color: var(--rojo); border-color: color-mix(in srgb, var(--rojo) 40%, transparent); }
</style>
