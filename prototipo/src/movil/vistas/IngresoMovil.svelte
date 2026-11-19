<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  import Logo from '$lib/ui/Logo.svelte';
  import {
    entrarEmpresarioCorreo,
    entrarEmpresarioPrueba,
    entrarFdeConQr,
    entrarFdePrueba,
  } from '../estado/sesion.svelte';

  let pestana = $state<'empresario' | 'fde'>('empresario');
  let correo = $state('');
  let contrasena = $state('');
  let errorForm = $state<string | null>(null);
  let avisoRecuperar = $state<string | null>(null);

  function enviarEmpresario(e: SubmitEvent) {
    e.preventDefault();
    avisoRecuperar = null;
    const res = entrarEmpresarioCorreo(correo, contrasena);
    if (!res.ok) {
      errorForm = res.error;
      return;
    }
    errorForm = null;
  }

  function olvidarClave() {
    errorForm = null;
    avisoRecuperar = correo.trim()
      ? `Simulado: enviamos un enlace de recuperación a ${correo.trim()}.`
      : 'Simulado: escribe tu correo arriba y te enviaremos un enlace para entrar sin complicaciones.';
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
      Elige cómo entras hoy. La app se adapta a tu papel sin pantallas de sobra.
    </p>

    <div class="movil-priv" style="margin-top:12px">
      <Icono nombre="candado" />
      <span>Sin analíticas. Tu audio no se comparte.</span>
    </div>
  </section>

  <section class="movil-card prueba" aria-label="Probar la maqueta">
    <span class="mono">Probar la maqueta</span>
    <p class="prueba-txt">Entra directo con datos de ejemplo para recorrer cada papel:</p>
    <div class="prueba-btns">
      <button type="button" class="btn-prueba emp" onclick={entrarEmpresarioPrueba}>
        <span class="p-ic"><Icono nombre="usuario" /></span>
        <span class="p-txt">
          <strong>Entrar como empresario de prueba</strong>
          <small>María Fonseca · Ferretería La Esquina</small>
        </span>
        <Icono nombre="sig" />
      </button>

      <button type="button" class="btn-prueba fde" onclick={entrarFdePrueba}>
        <span class="p-ic"><Icono nombre="qr" /></span>
        <span class="p-txt">
          <strong>Entrar como FDE de prueba</strong>
          <small>Jared · control remoto de escritorio</small>
        </span>
        <Icono nombre="sig" />
      </button>
    </div>
  </section>

  <section class="movil-card acceso">
    <div class="roles" role="tablist" aria-label="Tipo de acceso">
      <button
        type="button"
        role="tab"
        aria-selected={pestana === 'empresario'}
        class="rol-tab"
        onclick={() => { pestana = 'empresario'; errorForm = null; avisoRecuperar = null; }}
      >
        Soy empresario
      </button>
      <button
        type="button"
        role="tab"
        aria-selected={pestana === 'fde'}
        class="rol-tab"
        onclick={() => { pestana = 'fde'; errorForm = null; avisoRecuperar = null; }}
      >
        Soy FDE
      </button>
    </div>

    {#if pestana === 'empresario'}
      <form class="form-emp" onsubmit={enviarEmpresario} novalidate>
        <label class="campo">
          <span>Correo electrónico</span>
          <input
            type="email"
            autocomplete="email"
            placeholder="maria@tunegocio.com"
            bind:value={correo}
            aria-invalid={errorForm ? 'true' : undefined}
          />
        </label>

        <label class="campo">
          <span>Contraseña</span>
          <input
            type="password"
            autocomplete="current-password"
            placeholder="Tu contraseña"
            bind:value={contrasena}
          />
        </label>

        {#if errorForm}
          <p class="alerta-form" role="alert">{errorForm}</p>
        {/if}

        {#if avisoRecuperar}
          <p class="ok-form" role="status">{avisoRecuperar}</p>
        {/if}

        <button type="submit" class="movil-cta">Entrar</button>
        <button type="button" class="movil-link" onclick={olvidarClave}>
          Olvidé mi contraseña
        </button>
      </form>
    {:else}
      <div class="qr-fde">
        <p class="movil-sub">
          Sin contraseñas. Escanea el código QR que aparece en Castor de escritorio para conectar este celular.
        </p>

        <div class="visor-falso" aria-hidden="true">
          <div class="marco-cam">
            <span class="linea-scan"></span>
            <Icono nombre="qr" />
          </div>
          <span>Apunta al QR de tu computadora</span>
        </div>

        <button type="button" class="movil-cta" onclick={() => entrarFdeConQr('Jared')}>
          <Icono nombre="qr" />Simular escaneo
        </button>
      </div>
    {/if}
  </section>
</div>

<style>
  .ingreso { display: grid; gap: 12px; }
  .marca-top { display: flex; align-items: center; gap: 12px; margin-bottom: 8px; }
  .logo-big { width: 44px; height: 44px; flex: none; }

  .prueba { display: grid; gap: 8px; }
  .prueba-txt { margin: 0; font-size: 13.5px; color: var(--tx-2); }
  .prueba-btns { display: grid; gap: 8px; }
  .btn-prueba {
    width: 100%;
    min-height: 60px;
    padding: 10px 12px;
    border-radius: 15px;
    background: var(--bloque-2);
    border: 1px solid var(--line-2);
    display: flex;
    align-items: center;
    gap: 10px;
    text-align: left;
    transition: border-color 0.16s, background-color 0.16s;
  }
  .btn-prueba:hover { border-color: var(--lima); background: var(--hover); }
  .btn-prueba.emp .p-ic { background: rgba(124, 179, 66, 0.18); color: var(--ac); }
  .btn-prueba.fde .p-ic { background: var(--destacado); color: var(--destacado-2); }
  .p-ic {
    width: 40px; height: 40px; border-radius: 11px; display: grid; place-items: center; flex: none;
  }
  .p-txt { flex: 1; min-width: 0; display: grid; gap: 2px; }
  .p-txt strong { font-size: 14px; font-weight: 700; }
  .p-txt small { font-size: 12px; color: var(--tx-3); }

  .roles {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
    margin-bottom: 14px;
  }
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
  :global([data-theme='dark']) .rol-tab[aria-selected='true'] {
    color: var(--ac);
  }

  .form-emp { display: grid; gap: 12px; }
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

  .qr-fde { display: grid; gap: 12px; }
  .visor-falso {
    padding: 20px 14px;
    border-radius: 16px;
    background: var(--destacado);
    color: var(--destacado-2);
    display: grid;
    justify-items: center;
    gap: 10px;
    font-size: 13px;
    text-align: center;
  }
  .marco-cam {
    position: relative;
    width: 132px;
    height: 132px;
    border: 2px dashed var(--destacado-2);
    border-radius: 16px;
    display: grid;
    place-items: center;
    overflow: hidden;
  }
  .marco-cam :global(.ic) { width: 38px; height: 38px; opacity: 0.6; }
  .linea-scan {
    position: absolute;
    left: 8px;
    right: 8px;
    height: 2px;
    background: var(--lima);
    animation: scan-in 2.2s ease-in-out infinite;
  }
  @keyframes scan-in {
    0%, 100% { top: 14px; }
    50% { top: calc(100% - 16px); }
  }
</style>
