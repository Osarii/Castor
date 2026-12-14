<script lang="ts">
  import { iniciarAccesibilidad } from '$lib/estado/accesibilidad.svelte';
  iniciarAccesibilidad();
  import { onMount, untrack } from 'svelte';
  import { activarBrilloBotonesPrimarios, pulsacionPrimaria } from '$lib/ui/movimiento';
  onMount(() => {
    const detenerPulso = pulsacionPrimaria(document);
    const detenerBrillo = activarBrilloBotonesPrimarios(document);
    return () => { detenerPulso(); detenerBrillo(); };
  });
  import { trabajos, avisos, dispositivos, detenerRealtimeAvisos, tema, cambiarTema, cargarProyectos, cargarReuniones, cargarTareas, retroceder, irSeccion } from '$lib/estado';
  import { supabase } from '$lib/supabase';
  import { authFde, iniciarAuthEscritorio, actualizarCorreoEscritorio, invalidarSesionEscritorio } from '$lib/estado/authEscritorio.svelte';
  import AvisoCorreo from '$lib/modulos/ajustes/AvisoCorreo.svelte';
  import { datosCorreo } from '$lib/estado/correo';
  import LoginFdeEscritorio from '$lib/modulos/trabajos/LoginFdeEscritorio.svelte';
  import Recorrido from '$lib/shell/Recorrido.svelte';
  import { iniciarRecorrido, recorridoPendiente } from '$lib/shell/estadoRecorrido.svelte';
  import Actualizacion from '$lib/ui/Actualizacion.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import LimiteVista from '$lib/shell/LimiteVista.svelte';
  import FalloVista from '$lib/shell/FalloVista.svelte';
  import { abrirVistaDiferida } from '$lib/shell/cargaVistaModelo';
  import { procesarAvisos } from '$lib/servicios/vigilanteAvisos';
  import { reiniciarAvisosRemotos } from '$lib/servicios/avisosRemotos';
  import { sondearTareas, tareasUI } from '$lib/estado/tareas.svelte';
  import { sondearVisible } from '$lib/util/sondeo.svelte';
  import { enTauri as esEntornoTauri } from '$lib/util/tauri';
  import { invoke } from '@tauri-apps/api/core';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { iniciarTema } from '$lib/estado/tema.svelte';
  import { estresPintadoActivo } from '$lib/modulos/persistente/estresPintadoModelo';
  import { CLAVE_TRANSLUCIDEZ, iniciarAtajo, leerLocal, esMac } from '$lib/shell/escritorio.svelte';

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
  const etiqueta = enTauri ? getCurrentWindow().label : 'main';
  const rapido = etiqueta === 'panel-rapido';
  const estresPintado = estresPintadoActivo();

  onMount(() => {
    if (rapido || verPortalPublico || !authFde.configurado) return;
    // Adelanta el grafo mientras se resuelve la sesión o se muestra el login, también en producción.
    void import('$lib/shell/Principal.svelte').catch(() => {});
  });

  onMount(() => {
    if (!enTauri || etiqueta !== 'main' || estresPintado) return;
    void import('$lib/modulos/automatizaciones/motor/estado').then(({ motor }) => motor.iniciar())
      .catch(error => console.warn('No se pudo escuchar el motor de automatizaciones', error));
  });

  $effect(() => {
    if (!estresPintado || !authFde.usuario || rapido) return;
    let vigente = true;
    let detener: (() => void) | undefined;
    void import('$lib/modulos/persistente/estresPintado').then(({ iniciarEstresPintado }) => {
      if (vigente) detener = iniciarEstresPintado();
    });
    return () => { vigente = false; detener?.(); };
  });

  $effect(() => {
    if (rapido) return;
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
      if (usuario && !estresPintado) {
        void (async () => {
          await cargarProyectos();
          if (!vigente || authFde.usuario !== usuario) return;
          await cargarTareas();
        })();
        void cargarReuniones();
      }
    });
    return () => { vigente = false; };
  });

  // La primera vez que se abre esta versión, se ofrece el recorrido guiado.
  $effect(() => {
    if (rapido || estresPintado || !authFde.usuario || !recorridoPendiente()) return;
    const espera = setTimeout(iniciarRecorrido, 700);
    return () => clearTimeout(espera);
  });

  sondearVisible(sondearTareas, 5000, () => !rapido && !estresPintado && !!authFde.usuario, false, enTauri && esMac);

  $effect(() => {
    void authFde.usuario?.id;
    if (!rapido) reiniciarAvisosRemotos();
  });

  $effect(() => {
    if (!rapido && !estresPintado && enTauri && authFde.usuario && tareasUI.cargado) procesarAvisos(tareasUI.objetivos);
  });

  onMount(() => {
    if (!enTauri) return;
    const raiz = document.documentElement;
    const ventana = getCurrentWindow();
    const ajustarTransparencia = () => {
      if (esMac && !rapido) {
        void invoke<boolean>('escritorio_transparencia_reducida').then(reducida => {
          if (vigente) raiz.toggleAttribute('data-solido-sistema', reducida);
        }).catch(() => {});
      }
    };
    const actualizarFoco = (enfocada: boolean) => {
      raiz.toggleAttribute('data-ventana-inactiva', !enfocada);
      if (enfocada) ajustarTransparencia();
    };
    let vigente = true;
    let cancelar: (() => void) | undefined;
    let recibioEvento = false;
    ajustarTransparencia();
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
    const cancelarTema = iniciarTema();
    const raiz = document.documentElement;
    if (enTauri && esMac) raiz.toggleAttribute('data-marco-nativo', !rapido);
    const translucidez = () => raiz.toggleAttribute('data-translucida',
      enTauri && esMac && !rapido && leerLocal(CLAVE_TRANSLUCIDEZ) !== 'false');
    const ajuste = (evento: StorageEvent) => { if (evento.key === CLAVE_TRANSLUCIDEZ) translucidez(); };
    translucidez();
    window.addEventListener('storage', ajuste);
    if (rapido) return () => { cancelarTema(); window.removeEventListener('storage', ajuste); };
    const atajo = enTauri && !rapido ? iniciarAtajo() : undefined;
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
    return () => { atajo?.(); cancelarTema(); window.removeEventListener('storage', ajuste); suscripcion?.unsubscribe(); window.removeEventListener('focus', alVolver); document.removeEventListener('visibilitychange', actualizarVisibilidad); document.documentElement.removeAttribute('data-oculta'); };
  });
</script>

<svelte:window onkeydown={(e) => { if (!rapido && e.key === 'Escape' && !e.defaultPrevented && !document.querySelector('[role="dialog"][aria-modal="true"], dialog[open]')) retroceder(); }} />

{#if rapido}
  <LimiteVista mensaje="No se pudo abrir el panel rápido.">
    {#await abrirVistaDiferida(() => import('$lib/shell/PanelRapido.svelte'))}
      <p class="estado-escritorio" role="status">Abriendo panel rápido…</p>
    {:then modulo}<modulo.default />
    {:catch error}<FalloVista mensaje="No se pudo abrir el panel rápido." {error} />{/await}
  </LimiteVista>
{:else if verPortalPublico}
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
    <LimiteVista mensaje="No se pudo abrir la ventana principal.">
    {#await abrirVistaDiferida(() => import('$lib/shell/Principal.svelte'))}
      <p class="estado-escritorio" role="status">Abriendo Quimera…</p>
    {:then modulo}
      <modulo.default />
    {:catch error}
      <FalloVista mensaje="No se pudo abrir la ventana principal." {error} />
    {/await}
    </LimiteVista>
    <div class="avisos-flotantes">
      {#if enTauri}
        {#await import('$lib/modulos/automatizaciones/AvisoAutomatizaciones.svelte') then modulo}<modulo.default />{/await}
      {/if}
      <AvisoCorreo integrado abrir={() => irSeccion('ajustes')} />
      {#if enTauri}<Actualizacion />{/if}
    </div>
    <Recorrido />
  </div>
{/if}

<style>
  .app-shell { display:flex; height:100dvh; overflow:hidden; }
  @media (max-width:720px) { .saltar { left:16px; } }
  .avisos-flotantes{position:fixed;right:1rem;bottom:1rem;max-height:calc(100dvh - 5rem);overflow:auto;width:min(360px,calc(100vw - 2rem));z-index:50;display:grid;gap:.75rem}
  .saltar{position:fixed;top:8px;left:280px;z-index:100;transform:translateY(-150%);padding:9px 12px;background:var(--boton-pri);color:var(--sobre-boton-pri);border-radius:8px;font-weight:700}.saltar:focus-visible{transform:none;outline:2px solid var(--focus-line);outline-offset:2px}
  :global(:root[data-marco-nativo]) .puerta { inset-block-start:0; }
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
