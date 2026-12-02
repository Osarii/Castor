<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import { onMount } from 'svelte';
  import NombreMarca from '$lib/ui/NombreMarca.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import Logo from '$lib/ui/Logo.svelte';
  import { iniciarNavegacionMovil } from '../navegacion';
  import {
    entrarConCorreo,
    enviarRecuperacion,
    registrarCuentaEmpresario,
    sesion,
  } from '../estado/sesion.svelte';

  let vista = $state<'entrar' | 'crear' | 'qr'>('entrar');
  let correo = $state('');
  let contrasena = $state('');
  let nombre = $state('');
  let negocio = $state('');
  let mostrarClave = $state(false);
  let enviando = $state(false);
  let mensajeOk = $state<string | null>(null);
  let navegacion: ReturnType<typeof iniciarNavegacionMovil> | null = null;

  onMount(() => {
    navegacion = iniciarNavegacionMovil('ingreso', 'entrar', (ruta) => {
      if (ruta === 'entrar' || ruta === 'crear' || ruta === 'qr') {
        vista = ruta;
        sesion.error = null;
        mensajeOk = null;
      }
    });
    return () => navegacion?.destruir();
  });

  function cambiarVista(nueva: 'entrar' | 'crear' | 'qr') {
    navegacion?.ir(nueva);
  }

  async function enviarFormulario(e: SubmitEvent) {
    e.preventDefault();
    if (enviando) return;
    enviando = true;
    mensajeOk = null;
    if (vista === 'crear') {
      const res = await registrarCuentaEmpresario(correo, contrasena, nombre, negocio);
      if (res.ok && res.mensaje) mensajeOk = res.mensaje;
    } else {
      await entrarConCorreo(correo, contrasena);
    }
    enviando = false;
  }

  async function olvidarClave() {
    if (enviando) return;
    enviando = true;
    mensajeOk = null;
    const msg = await enviarRecuperacion(correo);
    if (msg) mensajeOk = msg;
    enviando = false;
  }
</script>

<div class="ingreso-limpio">
  {#if vista === 'qr'}
    {#await import('./EscanearQrMovil.svelte')}
      <p role="status">Abriendo escáner…</p>
    {:then modulo}<modulo.default oncancelar={() => navegacion?.volver()} />
    {:catch}
      <p transition:suave|global role="alert">No se pudo abrir el escáner.</p>
      <button type="button" class="movil-sec" onclick={() => navegacion?.volver()}>Volver a entrar</button>
    {/await}
  {:else}
    <div class="cab-marca">
      <span class="logo-grande" aria-hidden="true"><Logo /></span>
      <h1 class="titulo sr-only"><NombreMarca /></h1>
      <p class="movil-sub">Tu taller en el bolsillo</p>
    </div>

    <form class="form" onsubmit={enviarFormulario} novalidate>
      {#if vista === 'crear'}
        <label class="campo">
          <span>Nombre</span>
          <input
            type="text"
            autocomplete="name"
            placeholder="Tu nombre"
            bind:value={nombre}
          />
        </label>

        <label class="campo">
          <span>Negocio <small>(opcional)</small></span>
          <input
            type="text"
            autocomplete="organization"
            placeholder="Nombre de tu negocio"
            bind:value={negocio}
          />
        </label>
      {/if}

      <label class="campo">
        <span>Correo</span>
        <input
          type="email"
          inputmode="email"
          autocomplete="email"
          placeholder="nombre@negocio.com"
          bind:value={correo}
        />
      </label>

      <div class="campo">
        <label for="clave-movil">Contraseña</label>
        <div class="clave-wrap">
          <input
            id="clave-movil"
            type={mostrarClave ? 'text' : 'password'}
            autocomplete={vista === 'crear' ? 'new-password' : 'current-password'}
            placeholder="Tu contraseña"
            bind:value={contrasena}
          />
          <button
            type="button"
            class="btn-ojo"
            aria-label={mostrarClave ? 'Ocultar contraseña' : 'Mostrar contraseña'}
            aria-pressed={mostrarClave}
            onclick={() => (mostrarClave = !mostrarClave)}
          >
            <Icono nombre="ojo" />
          </button>
        </div>
      </div>

      {#if sesion.error}
        <p transition:suave|global class="msg-err" role="alert">{sesion.error}</p>
      {/if}

      {#if mensajeOk}
        <p class="msg-ok" role="status">{mensajeOk}</p>
      {/if}

      <button type="submit" class="movil-cta" disabled={enviando}>
        {#if enviando}
          {vista === 'crear' ? 'Creando cuenta…' : 'Entrando…'}
        {:else}
          {vista === 'crear' ? 'Crear cuenta' : 'Entrar'}
        {/if}
      </button>

      <div class="enlaces">
        {#if vista === 'entrar'}
          <button type="button" class="movil-link" onclick={() => cambiarVista('crear')}>
            Crear cuenta
          </button>
          <button type="button" class="movil-link" disabled={enviando} onclick={olvidarClave}>
            Olvidé mi contraseña
          </button>
        {:else}
          <button type="button" class="movil-link" onclick={() => cambiarVista('entrar')}>
            Ya tengo cuenta · Entrar
          </button>
        {/if}
      </div>
    </form>

    <div class="separador" aria-hidden="true"><span>o</span></div>

    <button type="button" class="movil-sec btn-fde" onclick={() => cambiarVista('qr')}>
      <Icono nombre="qr" />
      <span>Soy FDE · Entrar con QR</span>
    </button>
  {/if}

  <p class="priv-pie">
    <Icono nombre="candado" />
    <span>Sin analíticas. Tu audio no se comparte.</span>
  </p>
</div>

<style>
  .ingreso-limpio {
    display: grid;
    gap: 16px;
    padding: 12px 4px 8px;
  }
  .cab-marca {
    display: grid;
    justify-items: center;
    gap: 10px;
    text-align: center;
    margin-bottom: 4px;
  }
  .logo-grande { width: clamp(120px, 38vw, 164px); aspect-ratio: 1; }
  .sr-only { position: absolute; width: 1px; height: 1px; padding: 0; margin: -1px; overflow: hidden; clip-path: inset(50%); white-space: nowrap; }
  .titulo {
    margin: 0;
    font-size: 1.375rem;
    font-weight: 700;
    letter-spacing: -0.025em;
  }

  .form { display: grid; gap: 12px; }
  .campo { display: grid; gap: 5px; font-size: 0.84375rem; font-weight: 600; }
  .campo small { font-weight: 400; color: var(--txt3); }
  .campo input {
    width: 100%;
    min-height: 46px;
    padding: 0 14px;
    border-radius: 13px;
    border: 1px solid var(--linea2);
    background: var(--panel);
    color: var(--txt);
    font-weight: 400;
  }
  .clave-wrap { position: relative; display: flex; align-items: center; }
  .clave-wrap input { padding-right: 48px; }
  .btn-ojo {
    position: absolute;
    right: 2px;
    width: 44px;
    height: 44px;
    display: grid;
    place-items: center;
    border-radius: 11px;
    color: var(--txt2);
  }
  .btn-ojo:hover { color: var(--txt); }

  .msg-err {
    margin: 0;
    padding: 10px 12px;
    border-radius: 11px;
    background: var(--atnf);
    color: var(--atn);
    font-size: 0.8125rem;
  }
  .msg-ok {
    margin: 0;
    padding: 10px 12px;
    border-radius: 11px;
    background: var(--prif);
    color: var(--pri-t);
    font-size: 0.8125rem;
  }
  .enlaces {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .separador {
    display: flex;
    align-items: center;
    gap: 12px;
    color: var(--txt3);
    font-size: 0.78125rem;
  }
  .separador::before,
  .separador::after {
    content: '';
    flex: 1;
    height: 1px;
    background: var(--linea2);
  }

  .btn-fde { min-height: 48px; background: var(--panel); }

  .priv-pie {
    margin: 6px 0 0;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    font-size: 0.75rem;
    color: var(--txt3);
    text-align: center;
  }
  .priv-pie :global(.ic) { width: 14px; height: 14px; color: var(--pri-t); }
</style>
