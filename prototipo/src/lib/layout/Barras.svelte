<script lang="ts">
  import { nav, ir, abrirDevsec, cerrarMenuMovil } from '$lib/estado';
  import { modulos } from '$lib/modulos/registro';
  import Icono from '$lib/ui/Icono.svelte';
  import Logo from '$lib/ui/Logo.svelte';
  import Nav from '$lib/ui/Nav.svelte';
  import ListaProyectos from './ListaProyectos.svelte';
  import ListaChats from './ListaChats.svelte';
  import ModalCrearProyecto from './ModalCrearProyecto.svelte';
  import { authFde, cerrarSesionEscritorio } from '$lib/estado/authEscritorio.svelte';

  // Las opciones de DEVSEC salen del registro de módulos
  const opcionesFde = modulos.flatMap((m) => (m.enDevsec ? [{ id: m.id, nombre: m.titulo, ...m.enDevsec }] : []));

  const fdeActivo = $derived(nav.pantalla === 'lienzo' ? null : nav.pantalla);

  /** Crear proyectos está desactivado por ahora (se rehace después): sin botón «+» ni «Crear proyecto». */
  const CREAR_PROYECTOS = false;
  let modalCrearAbierto = $state(false);
  let botonVolver: HTMLButtonElement | undefined = $state();
  let botonDevsec: HTMLButtonElement | undefined = $state();
  function devsec(abrir: boolean, e: MouseEvent) {
    abrirDevsec(abrir);
    // Foco solo si se usó el teclado (detail 0); con ratón no se pinta el anillo
    if (e.detail === 0) requestAnimationFrame(() => (abrir ? botonVolver : botonDevsec)?.focus({ preventScroll: true }));
  }
</script>

{#snippet cuenta()}
  <div class="yo">
    <span class="av">FDE</span><span class="quien">Tu cuenta</span>
    {#if authFde.usuario}
      <button type="button" class="salir" title="Cerrar sesión" aria-label="Cerrar sesión" onclick={() => void cerrarSesionEscritorio()}>Cerrar sesión</button>
    {/if}
  </div>
{/snippet}

{#if nav.menuMovil}
  <button type="button" class="sb-fondo" aria-label="Cerrar menú" onclick={cerrarMenuMovil}></button>
{/if}

<div class="sb-wrap isla" class:menu-abierto={nav.menuMovil}>
  <aside class="sb sb-proyectos" aria-label="Proyectos" inert={nav.devsec}>
    <div class="marca"><span class="logo"><Logo /></span><b>Castor</b></div>
    <div class="sb-cuerpo">
      <div class="sec">
        <span>PROYECTOS</span>
        {#if CREAR_PROYECTOS}
        <button
          type="button"
          aria-label="Nuevo proyecto"
          title="Crear nuevo proyecto"
          onclick={() => { modalCrearAbierto = true; }}
        >
          <Icono nombre="mas" />
        </button>
        {/if}
      </div>
      <ListaProyectos onCrearProyecto={CREAR_PROYECTOS ? () => { modalCrearAbierto = true; } : undefined} />
      <ListaChats />
    </div>
    <div class="pie">
      <button class="devsec-btn" bind:this={botonDevsec} aria-expanded={nav.devsec} onclick={(e) => devsec(true, e)}>
        <Icono nombre="escudo" />
        <span><b>DEVSEC</b><small>Panel, reuniones y Castor</small></span>
        <Icono nombre="sig" clase="sig" />
      </button>
      {@render cuenta()}
    </div>
  </aside>

  <aside class="sb sb-fde" aria-label="DEVSEC" inert={!nav.devsec}>
    <button class="volver" bind:this={botonVolver} onclick={(e) => devsec(false, e)}><Icono nombre="atras" />Proyectos</button>
    <div class="fde-cab"><b><Icono nombre="escudo" />DEVSEC</b><small>Tu trabajo como FDE</small></div>
    <Nav items={opcionesFde} activo={fdeActivo} onelegir={(o) => ir(o.id)} escalonar>
      {#snippet item(o)}
        <Icono nombre={o.icono} />{o.nombre}{#if o.extra}<span class="n">{o.extra}</span>{/if}
      {/snippet}
    </Nav>
    <div class="pie">
      <div class="priv"><Icono nombre="candado" />Biblioteca privada: solo tú ves tus casos.</div>
      {@render cuenta()}
    </div>
  </aside>
</div>

<ModalCrearProyecto
  abierto={modalCrearAbierto}
  alCerrar={() => { modalCrearAbierto = false; }}
/>

<style>
  .sb-wrap { position: fixed; left: 10px; top: 10px; bottom: 10px; width: 252px; z-index: 20; border-radius: 18px; overflow: hidden; transition: transform 0.28s var(--e-cajon); }
  .sb-fondo { display: none; }
  @media (max-width: 720px) {
    .sb-wrap { transform: translateX(calc(-100% - 24px)); }
    .sb-wrap.menu-abierto { transform: none; }
    .sb-fondo {
      display: block;
      position: fixed;
      inset: 0;
      z-index: 19;
      background: rgba(11, 36, 20, 0.42);
    }
  }
  /* Capa propia desde el inicio: el primer cuadro del deslizamiento no tiene que dibujarlas */
  .sb { position: absolute; inset: 0; display: flex; flex-direction: column; padding: 14px 10px 10px; background: var(--isla); will-change: transform; backface-visibility: hidden; }
  .sb-proyectos { transition: transform var(--t-cajon) var(--e-cajon); }
  :global(.devsec) .sb-proyectos { transform: translateX(-30%); }
  .sb-fde { transform: translateX(100%); transition: transform var(--t-cajon) var(--e-cajon); }
  /* Sombra del cajón: solo visible abierto (antes se colaba como banda gris en modo claro) */
  .sb-fde::before {
    content: ''; position: absolute; top: 0; bottom: 0; left: -18px; width: 18px; pointer-events: none;
    background: linear-gradient(to left, rgba(0, 0, 0, 0.14), transparent); opacity: 0; transition: opacity var(--t-cajon);
  }
  :global(.devsec) .sb-fde { transform: none; }
  :global(.devsec) .sb-fde::before { opacity: 1; }

  .marca { display: flex; align-items: center; gap: 10px; padding: 2px 8px 16px; }
  .sb-cuerpo { flex: 1; min-height: 0; overflow-y: auto; display: flex; flex-direction: column; }
  .logo { width: 30px; height: 30px; color: var(--ac); }
  .marca b { font-weight: 700; font-size: 18px; letter-spacing: -0.02em; }
  .sec { display: flex; justify-content: space-between; align-items: center; padding: 0 8px 8px; font: 500 11px var(--mono); letter-spacing: 0.06em; color: var(--tx-3); }
  .sec button { width: 22px; height: 22px; display: grid; place-items: center; border-radius: 6px; color: var(--tx-3); }
  .sec button:hover { background: var(--hover); color: var(--tx); }
  .sec :global(.ic) { width: 15px; height: 15px; }

  .n { margin-left: auto; font: 500 11px var(--mono); color: var(--tx-3); }

  .pie { margin-top: auto; display: flex; flex-direction: column; gap: 8px; }
  .devsec-btn {
    display: flex; align-items: center; gap: 10px; padding: 10px 12px; border-radius: 13px; background: var(--lima);
    color: #0b2414; text-align: left; transition: transform 0.3s var(--e-res), box-shadow 0.3s;
  }
  .devsec-btn:hover { transform: translateY(-2px); box-shadow: 0 10px 24px -10px #7cb342; }
  .devsec-btn:active { transform: scale(0.97); }
  .devsec-btn b { display: block; font: 600 13px var(--mono); letter-spacing: 0.08em; }
  .devsec-btn small { display: block; font-size: 12px; color: #1d3b12; }
  .devsec-btn :global(.sig) { margin-left: auto; transition: transform 0.3s var(--e-out); }
  .devsec-btn:hover :global(.sig) { transform: translateX(3px); }
  .volver { display: flex; align-items: center; gap: 6px; padding: 6px 8px; border-radius: 9px; color: var(--tx-2); margin-bottom: 10px; align-self: flex-start; }
  .volver:hover { background: var(--hover); color: var(--tx); }
  .fde-cab { padding: 4px 8px 18px; }
  .fde-cab b { font: 700 30px/1 var(--sans); letter-spacing: -0.03em; display: flex; align-items: center; gap: 8px; }
  .fde-cab b :global(.ic) { width: 22px; height: 22px; color: var(--lima); }
  .fde-cab small { color: var(--tx-3); display: block; margin-top: 6px; }
  .priv { display: flex; gap: 8px; padding: 10px; border-radius: 12px; background: var(--bloque-2); color: var(--tx-2); font-size: 12.5px; }
  .priv :global(.ic) { color: var(--lima); }
  .yo { display: flex; align-items: center; gap: 8px; padding: 4px 6px; color: var(--tx-2); font-size: 12.5px; }
  .quien { flex: 1; min-width: 0; }
  .salir { margin-left: auto; padding: 3px 9px; border: 0; border-radius: 999px; background: var(--bloque-2); color: var(--tx-2); font: 500 11.5px var(--sans, inherit); cursor: pointer; }
  .salir:hover { color: var(--tx-1, var(--tx-2)); }
  .av { width: 24px; height: 24px; border-radius: 8px; background: var(--bloque-2); display: grid; place-items: center; font: 600 11px var(--mono); }
</style>
