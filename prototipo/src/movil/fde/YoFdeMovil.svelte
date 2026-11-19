<script lang="ts">
  import PrivacidadFde from '$lib/modulos/trabajos/PrivacidadFde.svelte';
  import VincularQr from '$lib/modulos/trabajos/VincularQr.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { cambiarRolMovil, cerrarSesionMovil, sesion } from '../estado/sesion.svelte';

  let subvista = $state<'vincular' | 'privacidad'>('vincular');
</script>

<div class="yo-fde">
  <section class="movil-card cab-yo">
    <span class="mono">Consultor FDE · control remoto</span>
    <h1 class="movil-h1">{sesion.usuario?.nombre ?? 'Consultor'}</h1>
    <p class="movil-sub">
      {sesion.usuario?.vinculadoPorQr ? 'Vinculado por código QR · sin contraseña' : 'Sesión activa'}
    </p>

    <div class="subtabs" role="tablist" aria-label="Opciones de tu cuenta FDE">
      <button
        type="button"
        role="tab"
        aria-selected={subvista === 'vincular'}
        class="subtab"
        onclick={() => (subvista = 'vincular')}
      >
        <Icono nombre="qr" />QR y equipos
      </button>
      <button
        type="button"
        role="tab"
        aria-selected={subvista === 'privacidad'}
        class="subtab"
        onclick={() => (subvista = 'privacidad')}
      >
        <Icono nombre="candado" />Privacidad
      </button>
    </div>
  </section>

  {#if subvista === 'vincular'}
    <VincularQr />
  {:else}
    <PrivacidadFde />
  {/if}

  <section class="movil-card acc-fde">
    <button type="button" class="movil-sec" onclick={cambiarRolMovil}>
      <Icono nombre="usuario" />Cambiar de rol (entrar como empresario)
    </button>
    <button type="button" class="btn-salir" onclick={cerrarSesionMovil}>
      Cerrar sesión
    </button>
  </section>
</div>

<style>
  .yo-fde { display: grid; gap: 12px; }
  .subtabs {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
    margin-top: 12px;
  }
  .subtab {
    min-height: 44px;
    border-radius: 12px;
    background: var(--bloque-2);
    border: 1px solid var(--line);
    color: var(--tx-2);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 7px;
    font-size: 13.5px;
    font-weight: 600;
  }
  .subtab[aria-selected='true'] {
    background: rgba(124, 179, 66, 0.18);
    color: var(--verde);
    border-color: var(--lima);
  }
  :global([data-theme='dark']) .subtab[aria-selected='true'] { color: var(--ac); }
  .acc-fde { display: grid; gap: 8px; }
  .btn-salir {
    width: 100%;
    min-height: 46px;
    border-radius: 13px;
    background: rgba(181, 58, 42, 0.12);
    color: #b53a2a;
    border: 1px solid rgba(181, 58, 42, 0.35);
    font-weight: 700;
    font-size: 14px;
  }
  :global([data-theme='dark']) .btn-salir { color: #f08a7e; border-color: rgba(240, 138, 126, 0.4); }
</style>
