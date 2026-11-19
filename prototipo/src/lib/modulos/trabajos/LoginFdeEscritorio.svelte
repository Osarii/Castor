<script lang="ts">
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
      <span class="mono">Castor de escritorio · FDE</span>
      <h3 class="tit">Inicia sesión para vincular tu celular</h3>
    </div>
  </div>

  <p class="desc">
    Entra con tu cuenta de consultor FDE. Luego podrás generar un código QR de un solo uso para abrir Castor en tu celular sin contraseñas.
  </p>

  <form class="form" onsubmit={enviar} novalidate>
    <label class="campo">
      <span>Correo de FDE</span>
      <input
        type="email"
        autocomplete="email"
        placeholder="consultor@castor.com"
        bind:value={correo}
      />
    </label>

    <div class="campo">
      <label for="clave-esc">Contraseña</label>
      <div class="clave-wrap">
        <input
          id="clave-esc"
          type={mostrar ? 'text' : 'password'}
          autocomplete="current-password"
          placeholder="Tu contraseña"
          bind:value={contrasena}
        />
        <button
          type="button"
          class="btn-ojo"
          aria-label={mostrar ? 'Ocultar contraseña' : 'Mostrar contraseña'}
          onclick={() => (mostrar = !mostrar)}
        >
          <Icono nombre="ojo" />
        </button>
      </div>
    </div>

    {#if authFde.error}
      <p class="err" role="alert">{authFde.error}</p>
    {/if}

    <button type="submit" class="trab-cta" disabled={enviando}>
      {enviando ? 'Verificando…' : 'Entrar como FDE'}
    </button>
  </form>
</div>

<style>
  .login-esc { display: grid; gap: 12px; }
  .cab { display: flex; align-items: center; gap: 12px; }
  .logo-e { width: 40px; height: 40px; flex: none; }
  .tit { margin: 2px 0 0; font-size: 18px; font-weight: 700; }
  .desc { margin: 0; font-size: 13.5px; color: var(--tx-2); line-height: 1.45; }
  .form { display: grid; gap: 12px; }
  .campo { display: grid; gap: 5px; font-size: 13.5px; font-weight: 600; }
  .campo input {
    width: 100%;
    min-height: 44px;
    padding: 0 13px;
    border-radius: 12px;
    border: 1px solid var(--line-2);
    background: var(--bloque-2);
    color: var(--tx);
    font-weight: 400;
  }
  .clave-wrap { position: relative; display: flex; align-items: center; }
  .clave-wrap input { padding-right: 46px; }
  .btn-ojo {
    position: absolute;
    right: 2px;
    width: 44px;
    height: 44px;
    display: grid;
    place-items: center;
    color: var(--tx-2);
  }
  .err {
    margin: 0;
    padding: 10px 12px;
    border-radius: 11px;
    background: var(--ambar-bg);
    color: var(--ambar);
    font-size: 13px;
  }
</style>
