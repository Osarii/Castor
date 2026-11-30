<script lang="ts">
  import { onMount } from 'svelte';
  import '@xterm/xterm/css/xterm.css';
  import { montarSesion } from './sesion';
  import type { SolicitudTerminal, TerminalAbierta } from './modelo';

  let { solicitud, visible }: { solicitud: SolicitudTerminal; visible: boolean } = $props();
  let host: HTMLDivElement;
  let sesion = $state<TerminalAbierta | null>(null);
  let error = $state('');
  let finalizada = $state(false);
  let controlador = $state<ReturnType<typeof montarSesion>>();
  $effect(() => controlador?.actualizarVisibilidad(visible));

  function iniciar() {
    controlador?.destruir(); controlador = undefined;
    sesion = null; error = ''; finalizada = false;
    try {
      controlador = montarSesion(host, solicitud, {
        alAbrir: abierta => { sesion = abierta; },
        alError: mensaje => { error = mensaje; },
        alFinalizar: () => { finalizada = true; },
      });
      controlador.actualizarVisibilidad(visible);
    } catch (e) { error = String(e); finalizada = true; }
  }
  onMount(() => { iniciar(); return () => controlador?.destruir(); });
</script>

<section class="sesion" hidden={!visible} aria-label={sesion?.titulo ?? 'Abriendo terminal'}>
  <header><strong>{sesion?.titulo ?? (solicitud.proveedor ? `${solicitud.proveedor === 'codex' ? 'Codex' : 'Claude'} · ${solicitud.nombreCuenta}` : 'Terminal del proyecto')}</strong><span>{finalizada ? 'Proceso terminado' : 'Solo entrada manual'}</span></header>
  {#if sesion}<code class="carpeta">{sesion.carpeta}</code>{/if}
  {#if sesion?.cli}<p>CLI disponible: <code>{sesion.cli}</code> (variable QUIMERA_CLI). Para iniciar sesión, escribe el comando del proveedor: <code>{sesion.titulo.startsWith('Claude ·') ? 'claude auth login' : 'codex login'}</code>. {sesion.titulo.startsWith('Claude ·') ? 'Claude puede compartir el llavero del sistema; la carpeta separa su configuración de archivo.' : ''}</p>{/if}
  {#if !sesion && !error}<p role="status">Abriendo terminal…</p>{/if}
  {#if error}<p role="alert">{error}</p>{#if finalizada}<button class="b" onclick={iniciar}>Reintentar</button>{/if}{/if}
  <div class="pantalla" bind:this={host}></div>
</section>
<style>
  .sesion{display:flex;flex-direction:column;min-height:0;height:100%;gap:6px;background:var(--panel);color:var(--txt)}.sesion[hidden]{display:none}
  header{display:flex;flex-wrap:wrap;justify-content:space-between;gap:8px;border-bottom:1px solid var(--linea);padding:8px 0}strong{overflow-wrap:anywhere}header span,p,.carpeta{font-size:var(--f-sec);color:var(--txt2)}p{margin:0}.carpeta{overflow-wrap:anywhere;user-select:text}
  .pantalla{flex:1;min-height:120px;overflow:hidden;font-size:var(--f-base)}.pantalla :global(.xterm){height:100%;padding:4px}.pantalla :global(.xterm-viewport){overscroll-behavior:contain}
</style>
