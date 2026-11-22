<script lang="ts">
  import { onMount } from 'svelte';
  import { nav, tema, cambiarTema, cargarProyectos, cargarReuniones, retroceder } from '$lib/estado';
  import { authFde, iniciarAuthEscritorio } from '$lib/estado/authEscritorio.svelte';
  import Hoy from '$lib/modulos/hoy/Hoy.svelte';
  import Reuniones from '$lib/modulos/reuniones/Reuniones.svelte';
  import Escucha from '$lib/modulos/escucha/Escucha.svelte';
  import Castor from '$lib/modulos/castor/Castor.svelte';
  import Lienzo from '$lib/modulos/lienzo/Lienzo.svelte';
  import Proyecto from '$lib/modulos/proyecto/Proyecto.svelte';
  import Lista from '$lib/modulos/proyecto/Lista.svelte';
  import LoginFdeEscritorio from '$lib/modulos/trabajos/LoginFdeEscritorio.svelte';
  import Barras from '$lib/layout/Barras.svelte';
  import IslaTop from '$lib/layout/IslaTop.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import Diagnostico from '$lib/diag/Diagnostico.svelte';
  import EscuchaPublico from '$lib/modulos/escucha-publico/EscuchaPublico.svelte';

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

  let proyectosCargados = false;
  const textoTema = $derived(tema.actual === 'dark' ? 'Cambiar a modo claro' : 'Cambiar a modo oscuro');


  $effect(() => {
    if (authFde.usuario && !proyectosCargados) {
      proyectosCargados = true;
      void cargarProyectos();
      void cargarReuniones();
    }
    if (!authFde.usuario) {
      proyectosCargados = false;
    }
  });

  onMount(() => {
    document.documentElement.dataset.theme = tema.actual;
    void iniciarAuthEscritorio();
    // Al cargar no se anima nada; las transiciones se habilitan dos cuadros después.
    requestAnimationFrame(() => requestAnimationFrame(() => document.documentElement.classList.remove('sin-trans')));
  });
</script>

<svelte:window onkeydown={(e) => { if (e.key === 'Escape' && !e.defaultPrevented) retroceder(); }} />

{#if verPortalPublico}
  <main class="puerta puerta-escucha-publico">
    <EscuchaPublico onCerrar={() => { verPortalPublico = false; }} />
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
      <span class="mono">Castor de escritorio</span>
      <h1>Cargando tu sesión…</h1>
    </section>
  </main>
{:else if !authFde.usuario}
  <main class="puerta">
    <button
      type="button"
      class="puerta-tema btn-ic"
      aria-label={textoTema}
      onclick={(e) => cambiarTema(e.currentTarget as HTMLElement)}
    >
      <Icono nombre={tema.actual === 'dark' ? 'sol' : 'luna'} />
    </button>
    <section class="puerta-card">
      <LoginFdeEscritorio />
      <div class="puerta-pie-publico">
        <button
          type="button"
          class="enlace-publico"
          onclick={() => { verPortalPublico = true; }}
        >
          Portal público de reportes y seguimiento →
        </button>
      </div>
    </section>
  </main>
{:else}
  {#if nav.proyecto}<Proyecto />
  {:else if nav.seccion === 'hoy'}<Hoy />
  {:else if nav.seccion === 'entradas'}{#if nav.entrada === 'reportes'}<Escucha />{:else}<Reuniones />{/if}
  {:else if nav.seccion === 'biblioteca'}<Castor />
  {:else if nav.vistaProyectos === 'lienzo'}<Lienzo />
  {:else}<Lista />{/if}

  <Barras />
  <IslaTop />
{/if}
{#if diag}<Diagnostico />{/if}

<style>
  .puerta {
    position: fixed;
    inset: 0;
    overflow: auto;
    display: grid;
    place-items: center;
    padding: 24px 16px;
    background: var(--bg);
  }
  .puerta-tema {
    position: fixed;
    top: 14px;
    right: 14px;
    width: 44px;
    height: 44px;
    background: var(--bloque);
    border: 1px solid var(--line);
    border-radius: 12px;
  }
  .puerta-card {
    width: min(420px, 100%);
    padding: 26px 24px;
    border-radius: 22px;
    background: var(--bloque);
    box-shadow: var(--sombra), 0 0 0 1px var(--line);
  }
  .puerta-card h1 {
    margin: 6px 0 8px;
    font-size: 24px;
    letter-spacing: -0.025em;
  }
  .puerta-card p {
    margin: 0;
    color: var(--tx-2);
    font-size: 14px;
    line-height: 1.45;
  }
  .puerta-card code {
    font-family: var(--mono);
    font-size: 12px;
  }
  .puerta-pie-publico {
    margin-top: 18px;
    padding-top: 14px;
    border-top: 1px dashed var(--line);
    text-align: center;
  }
  .enlace-publico {
    font-size: 13px;
    color: var(--tx-2);
    cursor: pointer;
    text-decoration: underline;
    text-underline-offset: 3px;
  }
  .enlace-publico:hover {
    color: var(--lima);
  }
  .puerta-escucha-publico {
    display: block;
    padding: 24px 16px;
  }
</style>
