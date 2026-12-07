<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import { onDestroy, onMount } from 'svelte';
  import { cambiarTema, tema } from '$lib/estado';
  import Icono from '$lib/ui/Icono.svelte';
  import { detenerAuthMovil, iniciarAuthMovil, sesion } from './estado/sesion.svelte';
  import FaltaSupabase from './vistas/FaltaSupabase.svelte';
  import IngresoMovil from './vistas/IngresoMovil.svelte';
  import { abrirActualizacion, actualizacion, consultarActualizacion, descartarActualizacion } from './servicios/actualizaciones.svelte';

  let sinConexion = $state(false);
  let abriendoActualizacion = $state(false);
  let errorActualizacion = $state(false);
  const textoTema = $derived(tema.actual === 'dark' ? 'Cambiar a modo claro' : 'Cambiar a modo oscuro');

  async function actualizar() {
    if (abriendoActualizacion) return;
    abriendoActualizacion = true;
    errorActualizacion = !(await abrirActualizacion());
    abriendoActualizacion = false;
  }

  onMount(() => {
    document.documentElement.dataset.theme = tema.actual;
    sinConexion = typeof navigator !== 'undefined' && navigator.onLine === false;
    void iniciarAuthMovil();
    void consultarActualizacion();
    const alVolver = () => { document.documentElement.toggleAttribute('data-oculta', document.hidden); if (!document.hidden) void consultarActualizacion(); };
    document.documentElement.toggleAttribute('data-oculta', document.hidden);
    document.addEventListener('visibilitychange', alVolver);
    window.addEventListener('focus', alVolver);
    const alFoco = () => {
      const activo = document.activeElement;
      document.body.classList.toggle('teclado-movil', activo instanceof HTMLInputElement || activo instanceof HTMLTextAreaElement);
    };
    const alSalirFoco = () => queueMicrotask(alFoco);
    const viewport = window.visualViewport;
    const ajustarViewport = () => {
      if (!viewport) return;
      document.documentElement.style.setProperty('--movil-alto-visible', `${viewport.height}px`);
      document.documentElement.style.setProperty('--movil-teclado-inset', `${Math.max(0, window.innerHeight - viewport.height - viewport.offsetTop)}px`);
    };
    document.addEventListener('focusin', alFoco);
    document.addEventListener('focusout', alSalirFoco);
    viewport?.addEventListener('resize', ajustarViewport);
    viewport?.addEventListener('scroll', ajustarViewport);
    ajustarViewport();
    requestAnimationFrame(() =>
      requestAnimationFrame(() => document.documentElement.classList.remove('sin-trans'))
    );
    return () => {
      document.removeEventListener('visibilitychange', alVolver);
      document.documentElement.removeAttribute('data-oculta');
      window.removeEventListener('focus', alVolver);
      document.removeEventListener('focusin', alFoco);
      document.removeEventListener('focusout', alSalirFoco);
      viewport?.removeEventListener('resize', ajustarViewport);
      viewport?.removeEventListener('scroll', ajustarViewport);
      document.documentElement.style.removeProperty('--movil-alto-visible');
      document.documentElement.style.removeProperty('--movil-teclado-inset');
      document.body.classList.remove('teclado-movil');
    };
  });

  onDestroy(() => detenerAuthMovil());
</script>

<svelte:window
  ononline={() => (sinConexion = false)}
  onoffline={() => (sinConexion = true)}
/>

<div class="movil-marco">
  <header class="top-movil">
    <div class="top-marca">
      <span class="top-logo" aria-hidden="true">Q</span>
      <strong>QUIMERA</strong>
      {#if sesion.perfil}
        <span class="rol-pill mono">
          {sesion.perfil.rol === 'empresario' ? 'Empresario' : 'FDE'}
        </span>
      {/if}
    </div>

    <div class="top-der">
      {#if sinConexion}
        <span class="offline-pill mono" role="status">Sin red</span>
      {/if}
      <button
        type="button"
        class="btn-tema"
        aria-label={textoTema}
        onclick={(e) => cambiarTema(e.currentTarget as HTMLElement)}
      >
        <Icono nombre={tema.actual === 'dark' ? 'sol' : 'luna'} />
      </button>
    </div>
  </header>

  {#if actualizacion.disponible}
    <section class="movil-card aviso-actualizacion" role="status" aria-live="polite">
      <span class="mono">Actualización disponible · {actualizacion.disponible.version}</span>
      <p class="movil-sub">{actualizacion.disponible.notas}</p>
      {#if errorActualizacion}<p transition:suave|global class="movil-sub" role="alert">No se pudo abrir la descarga. Inténtalo de nuevo.</p>{/if}
      <div class="acciones-actualizacion">
        <button type="button" class="movil-cta" disabled={abriendoActualizacion} onclick={() => void actualizar()}>{abriendoActualizacion ? 'Abriendo…' : 'Actualizar'}</button>
        <button type="button" class="movil-sec" onclick={descartarActualizacion}>Ahora no</button>
      </div>
    </section>
  {/if}

  {#if !sesion.configurado}
    <main class="movil-cuerpo sin-barra">
      <FaltaSupabase />
    </main>
  {:else if sesion.cargando}
    <main class="movil-cuerpo sin-barra">
      <section class="movil-card cargando" role="status" aria-live="polite">
        <span class="mono">Quimera móvil</span>
        <h1 class="movil-h1">Cargando tu sesión…</h1>
        <p class="movil-sub">Conectando con tu cuenta.</p>
      </section>
    </main>
  {:else if !sesion.perfil}
    <main class="movil-cuerpo sin-barra">
      <IngresoMovil />
    </main>
  {:else if sesion.perfil.rol === 'empresario'}
    {#await import('./empresario/AppEmpresario.svelte')}
      <main class="movil-cuerpo sin-barra" role="status">Cargando tu espacio…</main>
    {:then modulo}<modulo.default />
    {:catch}<main transition:suave|global class="movil-cuerpo sin-barra" role="alert">No se pudo abrir tu espacio. Reinicia la aplicación.</main>{/await}
  {:else}
    {#await import('./fde/AppFdeMovil.svelte')}
      <main class="movil-cuerpo sin-barra" role="status">Cargando tu espacio…</main>
    {:then modulo}<modulo.default />
    {:catch}<main transition:suave|global class="movil-cuerpo sin-barra" role="alert">No se pudo abrir tu espacio. Reinicia la aplicación.</main>{/await}
  {/if}
</div>

<style>
  .top-movil {
    position: sticky;
    top: 0;
    z-index: 20;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 8px 16px;
    background: var(--bg);
    border-bottom: 3px solid var(--txt);
  }
  .top-marca { display: flex; align-items: center; gap: 12px; min-width: 0; }
  .top-logo {
    width: 40px; height: 40px; flex: none; display: grid; place-items: center;
    background: var(--pri); color: #fff; border: 2px solid var(--txt);
    box-shadow: 5px 5px 0 var(--txt2);
    font: 900 1.55rem/1 Impact, Haettenschweiler, 'Arial Narrow Bold', sans-serif;
  }
  .top-marca strong {
    font: 900 1.55rem/1 Impact, Haettenschweiler, 'Arial Narrow Bold', 'Nunito Variable', sans-serif;
    letter-spacing: 0.045em; color: var(--txt);
  }
  .rol-pill {
    padding: 4px 7px;
    border-radius: 0;
    background: var(--panel-2);
    border: 1px solid var(--txt2);
    color: var(--txt2);
    font-size: 0.625rem;
    font-weight: 800;
    letter-spacing: 0.08em;
    text-transform: uppercase;
  }
  .top-der { display: flex; align-items: center; gap: 6px; }
  .offline-pill {
    padding: 4px 7px;
    border-radius: 0;
    background: var(--atnf);
    color: var(--atn);
    border: 1px solid currentColor;
    font-weight: 800;
    text-transform: uppercase;
  }
  .btn-tema {
    width: 44px;
    height: 44px;
    border-radius: 0;
    background: var(--panel);
    border: 2px solid var(--txt2);
    color: var(--txt);
    display: grid;
    place-items: center;
  }
  .btn-tema:hover { color: var(--txt); background: var(--panel-2); }
  .cargando { text-align: center; padding: 32px 18px; }
  .aviso-actualizacion { margin: 12px 14px 0; display: grid; gap: 10px; }
  .acciones-actualizacion { display: flex; gap: 8px; }
  .acciones-actualizacion button { flex: 1; }
</style>
