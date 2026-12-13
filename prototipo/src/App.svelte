<script lang="ts">
  import { iniciarAccesibilidad } from '$lib/estado/accesibilidad.svelte';
  iniciarAccesibilidad();
  import { onMount, untrack } from 'svelte';
  import { pulsacionPrimaria } from '$lib/ui/movimiento';
  onMount(() => pulsacionPrimaria(document));
  import { trabajos, avisos, dispositivos, detenerRealtimeAvisos, tema, cambiarTema, cargarProyectos, cargarReuniones, cargarTareas, retroceder, irSeccion } from '$lib/estado';
  import { supabase } from '$lib/supabase';
  import { authFde, iniciarAuthEscritorio, actualizarCorreoEscritorio, invalidarSesionEscritorio } from '$lib/estado/authEscritorio.svelte';
  import AvisoCorreo from '$lib/modulos/ajustes/AvisoCorreo.svelte';
  import { datosCorreo } from '$lib/estado/correo';
  import LoginFdeEscritorio from '$lib/modulos/trabajos/LoginFdeEscritorio.svelte';
  import Principal from '$lib/shell/Principal.svelte';
  import Paleta from '$lib/shell/Paleta.svelte';
  import Recorrido from '$lib/shell/Recorrido.svelte';
  import { iniciarRecorrido, recorridoPendiente } from '$lib/shell/estadoRecorrido.svelte';
  import Actualizacion from '$lib/ui/Actualizacion.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { procesarAvisos } from '$lib/servicios/vigilanteAvisos';
  import { reiniciarAvisosRemotos } from '$lib/servicios/avisosRemotos';
  import { sondearTareas, tareasUI } from '$lib/estado/tareas.svelte';
  import { sondearVisible } from '$lib/util/sondeo.svelte';
  import { enTauri as esEntornoTauri } from '$lib/util/tauri';
import { getCurrentWindow } from '@tauri-apps/api/window';

  let verPortalPublico = $state(
    typeof window !== 'undefined' &&
      (window.location.search.includes('escucha') ||
        window.location.search.includes('publico') ||
        window.location.search.includes('reportar') ||
        window.location.hash.includes('reportar') ||
        window.location.hash.includes('seguimiento')),
  );
  // El actualizador solo existe dentro de la app de escritorio (Tauri); en el navegador no se muestra.
  const enTauri = esEntornoTauri();

  $effect(() => {
    const usuario = authFde.usuario;
    let vigente = true;
    untrack(() => {
      detenerRealtimeAvisos();
      trabajos.lista = []; trabajos.perfil = null; trabajos.cargado = false; trabajos.error = null;
      trabajos.ultimoLanzamiento = null; trabajos.seleccionadoId = null; trabajos.ultimoTrabajoId = null;
      trabajos.hojaNuevoAbierta = false; trabajos.vista = 'inicio';
      avisos.lista = []; avisos.bannerActivo = null; avisos.cargado = false; avisos.error = null;
      dispositivos.codigoQr = null; dispositivos.recienVinculado = null; dispositivos.segundosRestantes = 0;
      dispositivos.lista = dispositivos.lista.filter(d => d.sistema !== 'movil');
      if (usuario) {
        void (async () => {
          await cargarProyectos();
          if (!vigente || authFde.usuario !== usuario) return;
          await cargarTareas();
          if (!vigente || authFde.usuario !== usuario) return;
        })();
        void cargarReuniones();
      }
    });
    return () => { vigente = false; };
  });

  // La primera vez que se abre esta versión, se ofrece el recorrido guiado.
  $effect(() => {
    if (!authFde.usuario || !recorridoPendiente()) return;
    const espera = setTimeout(iniciarRecorrido, 700);
    return () => clearTimeout(espera);
  });

  sondearVisible(sondearTareas, 5000, () => !!authFde.usuario, false);

  $effect(() => {
    void authFde.usuario?.id;
    reiniciarAvisosRemotos();
  });

  $effect(() => {
    if (enTauri && authFde.usuario && tareasUI.cargado) procesarAvisos(tareasUI.objetivos);
  });

  onMount(() => {
    if (!enTauri) return;
    const raiz = document.documentElement;
    const ventana = getCurrentWindow();
    const actualizarFoco = (enfocada: boolean) => raiz.toggleAttribute('data-ventana-inactiva', !enfocada);
    let vigente = true;
    let cancelar: (() => void) | undefined;
    let recibioEvento = false;
    void ventana.onFocusChanged(({ payload }) => {
      if (!vigente) return;
      recibioEvento = true;
      actualizarFoco(payload);
    }).then(async desuscribir => {
      if (!vigente) { desuscribir(); return; }
      cancelar = desuscribir;
      const enfocada = await ventana.isFocused();
      if (vigente && !recibioEvento) actualizarFoco(enfocada);
    }).catch(error => console.warn('No se pudo consultar el foco de la ventana', error));
    return () => {
      vigente = false;
      cancelar?.();
      raiz.removeAttribute('data-ventana-inactiva');
    };
  });

  onMount(() => {
    document.documentElement.dataset.theme = tema.actual;
    const alVolver = () => { if (!document.hidden && authFde.usuario?.correoPendiente) void actualizarCorreoEscritorio(); };
    const actualizarVisibilidad = () => {
      document.documentElement.toggleAttribute('data-oculta', document.hidden);
      alVolver();
    };
    actualizarVisibilidad();
    document.addEventListener('visibilitychange', actualizarVisibilidad);
    window.addEventListener('focus', alVolver);
    void iniciarAuthEscritorio();
    const suscripcion = supabase?.auth.onAuthStateChange((evento, sesion) => {
      if (evento === 'SIGNED_OUT') invalidarSesionEscritorio();
      if (sesion && sesion.user.id === authFde.usuario?.id && authFde.usuario) Object.assign(authFde.usuario, datosCorreo(sesion.user));
    }).data.subscription;
    return () => { suscripcion?.unsubscribe(); window.removeEventListener('focus', alVolver); document.removeEventListener('visibilitychange', actualizarVisibilidad); document.documentElement.removeAttribute('data-oculta'); };
  });
</script>

<svelte:window onkeydown={(e) => { if (e.key === 'Escape' && !e.defaultPrevented && !document.querySelector('[role="dialog"][aria-modal="true"], dialog[open]')) retroceder(); }} />

{#if verPortalPublico}
  <main class="puerta puerta-escucha-publico">
    {#await import('$lib/modulos/escucha-publico/EscuchaPublico.svelte')}<p role="status">Abriendo portal…</p>{:then modulo}<modulo.default onCerrar={() => { verPortalPublico = false; }} />{:catch}<p role="alert">No se pudo abrir el portal de reportes.</p>{/await}
  </main>
{:else if !authFde.configurado}
  <main class="puerta">
    <section class="puerta-card" role="alert">
      <span class="mono">Configuración pendiente</span>
      <h1>Falta configurar Supabase</h1>
      <p>Agrega <code>VITE_SUPABASE_URL</code> y <code>VITE_SUPABASE_ANON_KEY</code> en <code>.env.local</code> y reinicia.</p>
    </section>
  </main>
{:else if authFde.cargando}
  <main class="puerta">
    <section class="puerta-card" role="status" aria-live="polite">
      <span class="mono">Quimera de escritorio</span>
      <h1>Cargando tu sesión…</h1>
    </section>
  </main>
{:else if !authFde.usuario}
  <main class="puerta puerta-login">
    <button
      type="button"
      class="puerta-tema btn-ic"
      aria-label={tema.actual === 'dark' ? 'Cambiar a modo claro' : 'Cambiar a modo oscuro'}
      onclick={cambiarTema}
    >
      <Icono nombre={tema.actual === 'dark' ? 'sol' : 'luna'} />
    </button>
    <LoginFdeEscritorio abrirPortal={() => { verPortalPublico = true; }} />
  </main>
{:else}
  <a class="saltar" href="#seccion-activa">Saltar al contenido</a>
  <div id="contenido" class="app-shell" tabindex="-1">
    <Principal />
    <div class="avisos-flotantes">
      {#if enTauri}
        {#await import('$lib/modulos/automatizaciones/AvisoAutomatizaciones.svelte') then modulo}<modulo.default />{/await}
      {/if}
      <AvisoCorreo integrado abrir={() => irSeccion('ajustes')} />
      {#if enTauri}<Actualizacion />{/if}
    </div>
    <Paleta />
    <Recorrido />
  </div>
{/if}

<style>
  .app-shell { display:flex; height:100dvh; overflow:hidden; }
  @media (max-width:720px) { .saltar { left:16px; } }
  .avisos-flotantes{position:fixed;right:1rem;bottom:1rem;max-height:calc(100dvh - 5rem);overflow:auto;width:min(360px,calc(100vw - 2rem));z-index:50;display:grid;gap:.75rem}
  .saltar{position:fixed;top:8px;left:280px;z-index:100;transform:translateY(-150%);padding:9px 12px;background:var(--boton-pri);color:var(--sobre-boton-pri);border-radius:8px;font-weight:700}.saltar:focus-visible{transform:none;outline:2px solid var(--focus-line);outline-offset:2px}
  .puerta {
    position: fixed;
    inset: 0;
    overflow: auto;
    display: grid;
    place-items: center;
    padding: 24px 16px;
    background: var(--escritorio);
  }
  .puerta-tema {
    position: fixed;
    top: 14px;
    right: 14px;
    z-index: 2;
    background: transparent;
  }
  .puerta-card {
    width: min(360px, 100%);
    padding: 24px;
    border: 1px solid var(--borde);
    border-radius: var(--r-panel);
    background: var(--superficie);
    box-shadow: var(--sombra-panel);
  }
  .puerta-card h1 {
    margin: 6px 0 8px;
    font-size: 1.5rem;
    letter-spacing: -0.025em;
  }
  .puerta-card p {
    margin: 0;
    color: var(--txt2);
    font-size: 0.875rem;
    line-height: 1.45;
  }
  .puerta-card code {
    font-family: var(--mono);
    font-size: 0.75rem;
  }
  .puerta-login { padding:0; display:block; }
  .puerta-escucha-publico {
    display: block;
    padding: 24px 16px;
  }
</style>
