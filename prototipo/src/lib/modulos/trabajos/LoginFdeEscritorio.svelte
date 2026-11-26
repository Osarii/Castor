<script lang="ts">
  import NombreMarca from '$lib/ui/NombreMarca.svelte';
  import { authFde, entrarFdeEscritorio } from '$lib/estado/authEscritorio.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import Logo from '$lib/ui/Logo.svelte';

  let correo = $state('');
  let contrasena = $state('');
  let mostrar = $state(false);
  let enviando = $state(false);

  async function enviar(e: SubmitEvent) {
    e.preventDefault();
    if (enviando) return;
    enviando = true;
    await entrarFdeEscritorio(correo, contrasena);
    enviando = false;
  }
</script>

<div class="login-esc">
  <div class="cab">
    <span class="logo-e" aria-hidden="true"><Logo /></span>
    <div>
      <h1 class="tit"><NombreMarca /></h1>
      <span class="sub">Escritorio del consultor FDE</span>
    </div>
  </div>

  <form class="form" onsubmit={enviar} novalidate>
    <div class="campo">
      <label for="correo-esc">Correo</label>
      <div class="entrada" class:mal={!!authFde.error}>
        <input id="correo-esc" type="email" autocomplete="email" placeholder="consultor@empresa.com" bind:value={correo} />
      </div>
    </div>

    <div class="campo">
      <label for="clave-esc">Contraseña</label>
      <div class="entrada" class:mal={!!authFde.error}>
        <input
          id="clave-esc"
          type={mostrar ? 'text' : 'password'}
          autocomplete="current-password"
          placeholder="Tu contraseña"
          bind:value={contrasena}
        />
        <button type="button" aria-label={mostrar ? 'Ocultar contraseña' : 'Mostrar contraseña'} onclick={() => (mostrar = !mostrar)}>
          <Icono nombre="ojo" />
        </button>
      </div>
    </div>

    {#if authFde.error}
      <p class="ayuda mal" role="alert">{authFde.error}</p>
    {/if}

    <button type="submit" class="b primario grande ancho" disabled={enviando}>
      {enviando ? 'Verificando…' : 'Entrar'}
    </button>
    <p class="ayuda">Después podrás vincular tu celular con un código QR de un solo uso.</p>
  </form>
</div>

<style>
  .login-esc { display: grid; gap: 28px; }
  .cab { display: flex; align-items: center; gap: 12px; }
  .logo-e { width: 44px; height: 44px; flex: none; }
  .tit { margin: 0; font-size: 1.75rem; font-weight: 700; letter-spacing: -.01em; }
  .sub { font-size: var(--f-sec); color: var(--txt3); }
  .form { display: grid; gap: 18px; }
  .form .ayuda { margin: 0; }
  .entrada :global(.ic) { width: 15px; height: 15px; }
</style>
