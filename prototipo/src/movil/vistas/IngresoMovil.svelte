<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  import Logo from '$lib/ui/Logo.svelte';
  import {
    entrarConCorreo,
    enviarRecuperacion,
    registrarCuentaEmpresario,
    sesion,
  } from '../estado/sesion.svelte';

  let pestana = $state<'empresario' | 'fde'>('empresario');
  let modoEmp = $state<'entrar' | 'crear'>('entrar');
  let correo = $state('');
  let contrasena = $state('');
  let nombre = $state('');
  let negocio = $state('');
  let enviando = $state(false);
  let mensajeOk = $state<string | null>(null);

  function cambiarPestana(nueva: 'empresario' | 'fde') {
    pestana = nueva;
    sesion.error = null;
    mensajeOk = null;
  }

  async function enviarFormulario(e: SubmitEvent) {
    e.preventDefault();
    if (enviando) return;
    enviando = true;
    mensajeOk = null;
    if (pestana === 'empresario' && modoEmp === 'crear') {
      const res = await registrarCuentaEmpresario(correo, contrasena, nombre, negocio);
      if (res.ok && res.mensaje) mensajeOk = res.mensaje;
    } else {
      await entrarConCorreo(correo, contrasena);
    }
    enviando = false;
  }

  async function olvidarContrasena() {
    if (enviando) return;
    enviando = true;
    mensajeOk = null;
    const msg = await enviarRecuperacion(correo);
    if (msg) mensajeOk = msg;
    enviando = false;
  }
</script>

<div class="ingreso">
  <section class="movil-card bienvenida">
    <div class="marca-top">
      <span class="logo-big" aria-hidden="true"><Logo /></span>
      <div>
        <span class="mono">Castor móvil</span>
        <h1 class="movil-h1">Tu taller en el bolsillo</h1>
      </div>
    </div>
    <p class="movil-sub">
      Inicia sesión con tu cuenta de Castor. La app muestra las pantallas de tu rol automáticamente.
    </p>

    <div class="movil-priv" style="margin-top:12px">
      <Icono nombre="candado" />
      <span>Sin analíticas. Tu audio no se comparte.</span>
    </div>
  </section>

  <section class="movil-card acceso">
    <div class="roles" role="tablist" aria-label="Tipo de acceso">
      <button
        type="button"
        role="tab"
        aria-selected={pestana === 'empresario'}
        class="rol-tab"
        onclick={() => cambiarPestana('empresario')}
      >
        Soy empresario
      </button>
      <button
        type="button"
        role="tab"
        aria-selected={pestana === 'fde'}
        class="rol-tab"
        onclick={() => cambiarPestana('fde')}
      >
        Soy FDE
      </button>
    </div>

    {#if pestana === 'empresario'}
      <div class="submodos" role="group" aria-label="Acción de cuenta">
        <button
          type="button"
          class="sub-btn"
          aria-pressed={modoEmp === 'entrar'}
          onclick={() => { modoEmp = 'entrar'; sesion.error = null; mensajeOk = null; }}
        >
          Iniciar sesión
        </button>
        <button
          type="button"
          class="sub-btn"
          aria-pressed={modoEmp === 'crear'}
          onclick={() => { modoEmp = 'crear'; sesion.error = null; mensajeOk = null; }}
        >
          Crear cuenta
        </button>
      </div>
    {:else}
      <p class="nota-fde">
        Inicia sesión con tu correo y contraseña de consultor FDE. Tu rol se verifica directamente desde tu perfil.
      </p>
    {/if}

    <form class="form-auth" onsubmit={enviarFormulario} novalidate>
      {#if pestana === 'empresario' && modoEmp === 'crear'}
        <label class="campo">
          <span>Tu nombre</span>
          <input type="text" autocomplete="name" placeholder="Nombre y apellido" bind:value={nombre} />
        </label>
        <label class="campo">
          <span>Tu negocio <small>(opcional)</small></span>
          <input type="text" autocomplete="organization" placeholder="Ej. Ferretería Central" bind:value={negocio} />
        </label>
      {/if}

      <label class="campo">
        <span>Correo electrónico</span>
        <input
          type="email"
          autocomplete="email"
          placeholder="nombre@negocio.com"
          bind:value={correo}
        />
      </label>

      <label class="campo">
        <span>Contraseña</span>
        <input
          type="password"
          autocomplete={modoEmp === 'crear' ? 'new-password' : 'current-password'}
          placeholder="Mínimo 6 caracteres"
          bind:value={contrasena}
        />
      </label>

      {#if sesion.error}
        <p class="alerta-form" role="alert">{sesion.error}</p>
      {/if}

      {#if mensajeOk}
        <p class="ok-form" role="status">{mensajeOk}</p>
      {/if}

      <button type="submit" class="movil-cta" disabled={enviando}>
        {#if enviando}
          Verificando…
        {:else if pestana === 'empresario' && modoEmp === 'crear'}
          Crear cuenta
        {:else}
          Entrar
        {/if}
      </button>

      {#if !(pestana === 'empresario' && modoEmp === 'crear')}
        <button type="button" class="movil-link" disabled={enviando} onclick={olvidarContrasena}>
          Olvidé mi contraseña
        </button>
      {/if}
    </form>

    {#if pestana === 'fde'}
      <button type="button" class="qr-pronto" disabled aria-disabled="true">
        <Icono nombre="qr" />
        <span>Pronto: entrar con QR</span>
      </button>
    {/if}
  </section>
</div>

<style>
  .ingreso { display: grid; gap: 12px; }
  .marca-top { display: flex; align-items: center; gap: 12px; margin-bottom: 8px; }
  .logo-big { width: 44px; height: 44px; flex: none; }

  .roles { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; margin-bottom: 12px; }
  .rol-tab {
    min-height: 44px;
    border-radius: 12px;
    background: var(--bloque-2);
    border: 1px solid var(--line);
    color: var(--tx-2);
    font-weight: 600;
    font-size: 13.5px;
  }
  .rol-tab[aria-selected='true'] {
    background: rgba(124, 179, 66, 0.18);
    color: var(--verde);
    border-color: var(--lima);
  }
  :global([data-theme='dark']) .rol-tab[aria-selected='true'] { color: var(--ac); }

  .submodos { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; margin-bottom: 12px; }
  .sub-btn {
    min-height: 44px;
    border-radius: 10px;
    background: transparent;
    border: 1px solid var(--line);
    color: var(--tx-2);
    font-size: 13px;
    font-weight: 600;
  }
  .sub-btn[aria-pressed='true'] { background: var(--bloque-2); color: var(--tx); border-color: var(--line-2); }

  .nota-fde { margin: 0 0 12px; font-size: 13px; color: var(--tx-2); line-height: 1.45; }
  .form-auth { display: grid; gap: 12px; }
  .campo { display: grid; gap: 5px; font-size: 13.5px; font-weight: 600; }
  .campo small { font-weight: 400; color: var(--tx-3); }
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
  .alerta-form {
    margin: 0;
    padding: 10px 12px;
    border-radius: 11px;
    background: var(--ambar-bg);
    color: var(--ambar);
    font-size: 13px;
  }
  .ok-form {
    margin: 0;
    padding: 10px 12px;
    border-radius: 11px;
    background: rgba(124, 179, 66, 0.16);
    color: var(--ac);
    font-size: 13px;
  }
  .qr-pronto {
    margin-top: 12px;
    width: 100%;
    min-height: 44px;
    border-radius: 12px;
    background: var(--bloque-2);
    border: 1px dashed var(--line-2);
    color: var(--tx-3);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    font-size: 13px;
    font-weight: 600;
    opacity: 0.72;
    cursor: not-allowed;
  }
</style>
