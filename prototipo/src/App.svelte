<script lang="ts">
  import { iniciarAccesibilidad } from '$lib/estado/accesibilidad.svelte';
  iniciarAccesibilidad();
  import { onMount, tick } from 'svelte';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { nav, tema, cambiarTema, cargarProyectos, cargarReuniones, cargarTareas, tareasVisibles, irProyecto, irPestana, retroceder } from '$lib/estado';
  import { pasoSiguiente } from '$lib/estado/tareasModelo';
  import { authFde, iniciarAuthEscritorio } from '$lib/estado/authEscritorio.svelte';
  import LoginFdeEscritorio from '$lib/modulos/trabajos/LoginFdeEscritorio.svelte';
  import Ventana from './lib/shell/Ventana.svelte';
  import BarraTitulo from '$lib/shell/BarraTitulo.svelte';
  import Arbol from '$lib/shell/Arbol.svelte';
  import PanelDerecho from '$lib/shell/PanelDerecho.svelte';
  import Riel from '$lib/shell/Riel.svelte';
  import Paleta from '$lib/shell/Paleta.svelte';
  import Recorrido from '$lib/shell/Recorrido.svelte';
  import { iniciarRecorrido, recorridoPendiente } from '$lib/shell/estadoRecorrido.svelte';
  import BarraEscritorio from '$lib/shell/BarraEscritorio.svelte';
  import Actualizacion from '$lib/ui/Actualizacion.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import Diagnostico from '$lib/diag/Diagnostico.svelte';
  import { procesarAvisos } from '$lib/servicios/vigilanteAvisos';
  import { tareasUI } from '$lib/estado/tareas.svelte';
  import { sondearVisible } from '$lib/util/sondeo.svelte';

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
  const enTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

  let proyectosCargados = false;
  const tareaActual = $derived(tareasVisibles().find((t) => t.id === nav.tarea));
  const paso = $derived(pasoSiguiente(tareaActual?.estado ?? 'dormida', nav.pestana === 'diseno' ? 'chat' : (nav.pestana as 'chat' | 'fases' | 'diff')));
  let entradaElegida = false;
  let contenido = $state<HTMLDivElement>();
  let vistaAnterior = '';
  $effect(() => {
    const vista = [nav.seccion, nav.proyecto, nav.tarea, nav.pestana, nav.entrada].join(':');
    if (!vistaAnterior || vistaAnterior === vista) { vistaAnterior = vista; return; }
    vistaAnterior = vista;
    if (movimientoReducido()) return;
    void tick().then(() => {
      if (!movimientoReducido()) contenido?.animate(
        [{ transform:'translateY(5px)', opacity:.72 }, { transform:'none', opacity:1 }],
        { duration:170, easing:'cubic-bezier(.2,.8,.2,1)' },
      );
    });
  });


  $effect(() => {
    if (authFde.usuario && !proyectosCargados) {
      proyectosCargados = true;
      void (async () => {
        await cargarProyectos();
        await cargarTareas();
        if (!entradaElegida && nav.seccion === 'proyectos' && !nav.proyecto) {
          const primeras = tareasVisibles().find((t) => t.estado === 'necesita');
          const id = primeras?.proyecto.id ?? undefined;
          if (id) irProyecto(id);
          entradaElegida = true;
        }
      })();
      void cargarReuniones();
    }
    if (!authFde.usuario) {
      proyectosCargados = false;
      entradaElegida = false;
    }
  });

  // La primera vez que se abre esta versión, se ofrece el recorrido guiado.
  $effect(() => {
    if (!authFde.usuario || !recorridoPendiente()) return;
    const espera = setTimeout(iniciarRecorrido, 700);
    return () => clearTimeout(espera);
  });

  sondearVisible(cargarTareas, 5000, () => !!authFde.usuario, false);

  $effect(() => {
    if (enTauri && authFde.usuario && tareasUI.cargado) procesarAvisos(tareasUI.objetivos);
  });

  onMount(() => {
    document.documentElement.dataset.theme = tema.actual;
    const actualizarVisibilidad = () => document.documentElement.toggleAttribute('data-oculta', document.hidden);
    actualizarVisibilidad();
    document.addEventListener('visibilitychange', actualizarVisibilidad);
    void iniciarAuthEscritorio();
    // Al cargar no se anima nada; las transiciones se habilitan dos cuadros después.
    requestAnimationFrame(() => requestAnimationFrame(() => document.documentElement.classList.remove('sin-trans')));
    return () => { document.removeEventListener('visibilitychange', actualizarVisibilidad); document.documentElement.removeAttribute('data-oculta'); };
  });
</script>

<svelte:window onkeydown={(e) => { if (e.key === 'Escape' && !e.defaultPrevented && !document.querySelector('[role="dialog"][aria-modal="true"]')) retroceder(); }} />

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
  <main class="puerta">
    <button
      type="button"
      class="puerta-tema btn-ic"
      aria-label={tema.actual === 'dark' ? 'Cambiar a modo claro' : 'Cambiar a modo oscuro'}
      onclick={(e) => cambiarTema(e.currentTarget as HTMLElement)}
    >
      <Icono nombre={tema.actual === 'dark' ? 'sol' : 'luna'} />
    </button>
    <section class="puerta-card">
      <LoginFdeEscritorio />
      <div class="puerta-pie-publico">
        <button
          type="button"
          class="b fantasma ancho"
          onclick={() => { verPortalPublico = true; }}
        >
          Abrir el portal público de reportes
        </button>
      </div>
    </section>
  </main>
{:else}
  <a class="saltar" href="#contenido">Saltar al contenido</a>
  <div id="contenido" class="app-shell" tabindex="-1">
    <Ventana arbolVisible={nav.arbolVisible || nav.menuMovil} derechoVisible={!!(nav.proyecto && tareaActual && nav.pestana !== 'diseno')}>
      {#snippet titulo()}<BarraTitulo />{/snippet}
      {#snippet escritorioBarra()}<BarraEscritorio />{/snippet}
      {#snippet riel()}<Riel />{/snippet}
      {#snippet arbol()}<Arbol />{/snippet}
      <main class="app-main" id="vista-principal" tabindex="-1">
      <div class="app-content" bind:this={contenido}>
        {#if nav.proyecto}
          {#await import('$lib/modulos/proyecto/Proyecto.svelte')}<p role="status">Abriendo proyecto…</p>{:then modulo}<modulo.default />{:catch}<p role="alert">No se pudo abrir el proyecto.</p>{/await}
        {:else if nav.seccion === 'hoy'}
          {#await import('$lib/modulos/proyecto/Lista.svelte')}<p role="status">Abriendo tareas…</p>{:then modulo}<modulo.default />{:catch}<p role="alert">No se pudieron abrir las tareas.</p>{/await}
        {:else if nav.seccion === 'entradas'}
          {#if nav.entrada === 'reportes'}
            {#await import('$lib/modulos/escucha/Escucha.svelte')}<p role="status">Abriendo reportes…</p>{:then modulo}<modulo.default />{:catch}<p role="alert">No se pudieron abrir los reportes.</p>{/await}
          {:else}
            {#await import('$lib/modulos/reuniones/Reuniones.svelte')}<p role="status">Abriendo reuniones…</p>{:then modulo}<modulo.default />{:catch}<p role="alert">No se pudieron abrir las reuniones.</p>{/await}
          {/if}
        {:else if nav.seccion === 'biblioteca'}
          {#await import('$lib/modulos/castor/Castor.svelte')}<p role="status">Abriendo biblioteca…</p>{:then modulo}<modulo.default />{:catch}<p role="alert">No se pudo abrir la biblioteca.</p>{/await}
        {:else if nav.seccion === 'ajustes'}
          {#await import('$lib/modulos/ajustes/Ajustes.svelte')}<p role="status">Abriendo ajustes…</p>{:then modulo}<modulo.default />{:catch}<p role="alert">No se pudieron abrir los ajustes.</p>{/await}
        {:else}
          {#await import('$lib/modulos/proyecto/Lista.svelte')}<p role="status">Abriendo tareas…</p>{:then modulo}<modulo.default />{:catch}<p role="alert">No se pudieron abrir las tareas.</p>{/await}
        {/if}
      </div>
      {#if nav.proyecto && tareaActual && paso.accion}
        <div class="app-next" role="region" aria-label="Siguiente paso"><span class="pil {tareaActual?.estado ?? 'dormida'}">{paso.titulo}</span><p>{paso.texto}</p><button class="b" onclick={() => irPestana(paso.accion!)}>{paso.etiqueta}</button></div>
      {/if}
      </main>
      {#snippet derecho()}<PanelDerecho />{/snippet}
    </Ventana>
    <Paleta />
    <Recorrido />
    {#if enTauri}<div class="aviso-actualizacion"><Actualizacion /></div>{/if}
  </div>
{/if}
{#if diag}<Diagnostico />{/if}

<style>
  .aviso-actualizacion{position:fixed;right:16px;bottom:72px;width:min(360px,calc(100vw - 32px));z-index:50}
  :global(.app-main){min-width:0;min-height:0;display:flex;flex-direction:column;overflow:hidden;background:var(--centro)}
  :global(.app-content){flex:1;min-height:0;overflow:auto;padding:18px 24px 24px}
  .app-next{flex:none;display:flex;align-items:center;gap:12px;min-height:40px;padding:6px 16px;border-top:1px solid var(--linea);background:var(--panel-2)}.app-next p{flex:1;min-width:0;margin:0;font-size: var(--f-sec);color:var(--txt2);overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
  .saltar{position:fixed;top:8px;left:280px;z-index:100;transform:translateY(-150%);padding:9px 12px;background:var(--pri);color:var(--sobre-pri);border-radius:8px;font-weight:700}.saltar:focus-visible{transform:none;outline:2px solid var(--pri);outline-offset:2px}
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
  .puerta-pie-publico {
    margin-top: 16px;
    padding-top: 12px;
    border-top: 1px solid var(--linea);
  }
  @media(max-width: 720px) { :global(.app-content){padding:14px}:global(.app-main){height:100%}.saltar { left: 16px; } }
  .puerta-escucha-publico {
    display: block;
    padding: 24px 16px;
  }
</style>
