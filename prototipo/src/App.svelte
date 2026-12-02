<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import { iniciarAccesibilidad } from '$lib/estado/accesibilidad.svelte';
  iniciarAccesibilidad();
  import { onMount, untrack } from 'svelte';
  import { trabajos, avisos, dispositivos, detenerRealtimeAvisos } from '$lib/estado';
  import { supabase } from '$lib/supabase';
  import { nav, tema, cambiarTema, cargarProyectos, cargarReuniones, cargarTareas, tareasVisibles, irProyecto, retroceder } from '$lib/estado';
  import { authFde, iniciarAuthEscritorio, actualizarCorreoEscritorio, invalidarSesionEscritorio } from '$lib/estado/authEscritorio.svelte';
  import AvisoCorreo from '$lib/modulos/ajustes/AvisoCorreo.svelte';
  import { datosCorreo } from '$lib/estado/correo';
  import { mostrarPrincipal } from '$lib/shell/escritorio.svelte';
  import { irSeccion } from '$lib/estado';
  import LoginFdeEscritorio from '$lib/modulos/trabajos/LoginFdeEscritorio.svelte';
  import Ventana from './lib/shell/Ventana.svelte';
  import BarraTitulo from '$lib/shell/BarraTitulo.svelte';
  import Arbol from '$lib/shell/Arbol.svelte';
  import Riel from '$lib/shell/Riel.svelte';
  import Paleta from '$lib/shell/Paleta.svelte';
  import Recorrido from '$lib/shell/Recorrido.svelte';
  import { iniciarRecorrido, recorridoPendiente } from '$lib/shell/estadoRecorrido.svelte';
  import BarraEscritorio from '$lib/shell/BarraEscritorio.svelte';
  import Actualizacion from '$lib/ui/Actualizacion.svelte';
  import EntradaAsistente from '$lib/modulos/asistente/EntradaAsistente.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { procesarAvisos } from '$lib/servicios/vigilanteAvisos';
  import { reiniciarAvisosRemotos } from '$lib/servicios/avisosRemotos';
  import { tareasUI } from '$lib/estado/tareas.svelte';
  import { escritorio } from '$lib/shell/escritorio.svelte';
  import { sondearVisible } from '$lib/util/sondeo.svelte';
  import { enTauri as esEntornoTauri } from '$lib/util/tauri';

  let verPortalPublico = $state(
    typeof window !== 'undefined' &&
      (window.location.search.includes('escucha') ||
        window.location.search.includes('publico') ||
        window.location.search.includes('reportar') ||
        window.location.hash.includes('reportar') ||
        window.location.hash.includes('seguimiento')),
  );
  // Solo en la compilación de diagnóstico (VITE_DIAG=1); en la normal no se incluye.
  const diag = import.meta.env.VITE_DIAG === '1';
  // El actualizador solo existe dentro de la app de escritorio (Tauri); en el navegador no se muestra.
  const enTauri = esEntornoTauri();

  let entradaElegida = false;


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
      entradaElegida = false;
      if (usuario) {
        void (async () => {
          await cargarProyectos();
          if (!vigente || authFde.usuario !== usuario) return;
          await cargarTareas();
          if (!vigente || authFde.usuario !== usuario) return;
          if (!entradaElegida && nav.seccion === 'proyectos' && !nav.proyecto) {
            const primeras = tareasVisibles().find(t => t.estado === 'necesita');
            if (primeras) irProyecto(primeras.proyecto.id);
            entradaElegida = true;
          }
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

  sondearVisible(cargarTareas, 5000, () => !!authFde.usuario && [...escritorio.trabajos, ...escritorio.paneles].some(v => !v.minimizada), false);

  $effect(() => {
    void authFde.usuario?.id;
    reiniciarAvisosRemotos();
  });

  $effect(() => {
    if (enTauri && authFde.usuario && tareasUI.cargado) procesarAvisos(tareasUI.objetivos);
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
    // Al cargar no se anima nada; las transiciones se habilitan dos cuadros después.
    requestAnimationFrame(() => requestAnimationFrame(() => document.documentElement.classList.remove('sin-trans')));
    return () => { suscripcion?.unsubscribe(); window.removeEventListener('focus', alVolver); document.removeEventListener('visibilitychange', actualizarVisibilidad); document.documentElement.removeAttribute('data-oculta'); };
  });
</script>

<svelte:window onkeydown={(e) => { if (e.key === 'Escape' && !e.defaultPrevented && !document.querySelector('[role="dialog"][aria-modal="true"]')) retroceder(); }} />

{#if verPortalPublico}
  <main class="puerta puerta-escucha-publico">
    {#await import('$lib/modulos/escucha-publico/EscuchaPublico.svelte')}<p role="status">Abriendo portal…</p>{:then modulo}<modulo.default onCerrar={() => { verPortalPublico = false; }} />{:catch}<p transition:suave|global role="alert">No se pudo abrir el portal de reportes.</p>{/await}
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
      onclick={(e) => cambiarTema(e.currentTarget as HTMLElement)}
    >
      <Icono nombre={tema.actual === 'dark' ? 'sol' : 'luna'} />
    </button>
    <LoginFdeEscritorio abrirPortal={() => { verPortalPublico = true; }} />
  </main>
{:else}
  <a class="saltar" href="#contenido">Saltar al contenido</a>
  <div id="contenido" class="app-shell" tabindex="-1">
    <Ventana arbolVisible={nav.arbolVisible || nav.menuMovil}>
      {#snippet titulo()}<BarraTitulo />{/snippet}
      {#snippet escritorioBarra(mascota)}<BarraEscritorio {mascota} />{/snippet}
      {#snippet riel()}<Riel />{/snippet}
      {#snippet arbol()}<Arbol />{/snippet}
      {#snippet mascota()}{#if enTauri}<EntradaAsistente />{/if}{/snippet}
    </Ventana>
    <div class="avisos-flotantes">
      {#if enTauri}
        {#await import('$lib/modulos/automatizaciones/AvisoAutomatizaciones.svelte') then modulo}<modulo.default />{/await}
      {/if}
      <AvisoCorreo integrado abrir={() => { mostrarPrincipal(); irSeccion('ajustes'); }} />
      {#if enTauri}<Actualizacion />{/if}
    </div>
    <Paleta />
    <Recorrido />
  </div>
{/if}
{#if diag}{#await import('$lib/diag/Diagnostico.svelte') then modulo}<modulo.default />{/await}{/if}

<style>
  .avisos-flotantes{position:fixed;right:1rem;bottom:calc(var(--borde-barra-inferior,72px) + 3.5rem);max-height:calc(100dvh - var(--borde-barra-inferior,72px) - var(--borde-barra-superior,72px) - 4rem);overflow:auto;width:min(360px,calc(100vw - 2rem));z-index:50;display:grid;gap:.75rem}
  .app-shell:has(:global(.entrada-asistente [aria-expanded='true'])) .avisos-flotantes{display:none}
  :global(.app-main){min-width:0;min-height:0;display:flex;flex-direction:column;overflow:hidden;background:var(--centro)}
  :global(.app-content){flex:1;min-height:0;overflow:auto;padding:18px 24px 24px}
  .saltar{position:fixed;top:8px;left:280px;z-index:100;transform:translateY(-150%);padding:9px 12px;background:var(--pri);color:var(--sobre-pri);border-radius:8px;font-weight:700}.saltar:focus-visible{transform:none;outline:2px solid var(--focus-line);outline-offset:2px}
  .puerta {
    position: fixed;
    inset: 0;
    overflow: auto;
    display: grid;
    place-items: center;
    padding: 24px 16px;
    background: radial-gradient(ellipse at 10% 5%,var(--halo-escritorio),transparent 60%),var(--escritorio);
  }
  .puerta-tema {
    position: fixed;
    top: 14px;
    right: 14px;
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
  .puerta-tema { z-index:2; }
  @media(max-width: 720px) { :global(.app-content){padding:14px}:global(.app-main){height:100%}.saltar { left: 16px; } }
  .puerta-escucha-publico {
    display: block;
    padding: 24px 16px;
  }
</style>
