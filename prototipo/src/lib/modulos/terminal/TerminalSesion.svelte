<script lang="ts">
  import { onMount } from 'svelte';
  import { plegable } from '$lib/ui/transicion';
  import '@xterm/xterm/css/xterm.css';
  import { montarSesion } from './sesion';
  import type { SolicitudTerminal, TerminalAbierta } from './modelo';

  let { solicitud, visible, alEstado = () => {} }: { solicitud: SolicitudTerminal; visible: boolean; alEstado?: (estado: string, titulo?: string) => void } = $props();
  let host: HTMLDivElement;
  let sesion = $state<TerminalAbierta | null>(null);
  let error = $state('');
  let finalizada = $state(false);
  let controlador = $state<ReturnType<typeof montarSesion>>();
  $effect(() => controlador?.actualizarVisibilidad(visible));

  function iniciar() {
    controlador?.destruir(); controlador = undefined;
    sesion = null; error = ''; finalizada = false;
    alEstado('Abriendo');
    try {
      controlador = montarSesion(host, solicitud, {
        alAbrir: abierta => { sesion = abierta; alEstado('En ejecución', abierta.titulo); },
        alError: mensaje => { error = mensaje; alEstado('Error'); },
        alFinalizar: () => { finalizada = true; alEstado(error ? 'Error' : 'Terminada'); },
      });
      controlador.actualizarVisibilidad(visible);
    } catch (e) { error = String(e); finalizada = true; alEstado('Error'); }
  }
  onMount(() => { iniciar(); return () => controlador?.destruir(); });
</script>

<section class="sesion" hidden={!visible} aria-label={sesion?.titulo ?? 'Abriendo terminal'}>
  <header><span role="status">{error ? 'Error' : finalizada ? 'Proceso terminado' : sesion ? 'En ejecución · Entrada manual' : 'Abriendo'}</span>{#if sesion}<code class="carpeta" title={sesion.carpeta}>{sesion.carpeta}</code>{/if}</header>
  {#if sesion?.cli}<details use:plegable><summary>CLI y ayuda de inicio de sesión</summary><p>CLI: <code>{sesion.cli}</code> (<code>QUIMERA_CLI</code>). Para iniciar sesión: <code>{sesion.titulo.startsWith('Claude ·') ? 'claude auth login' : 'codex login'}</code>. {sesion.titulo.startsWith('Claude ·') ? 'Claude puede compartir el llavero del sistema; la carpeta separa su configuración de archivo.' : ''}</p></details>{/if}
  {#if !sesion && !error}<p role="status">Abriendo terminal…</p>{/if}
  {#if error}<p role="alert">{error}</p>{#if finalizada}<button class="b" onclick={iniciar}>Reintentar</button>{/if}{/if}
  <div class="pantalla" bind:this={host}></div>
</section>
<style>
  .sesion{display:flex;flex-direction:column;min-height:0;height:100%;gap:6px;background:var(--panel);color:var(--txt)}.sesion[hidden]{display:none}
  header{display:flex;align-items:center;gap:12px;padding:4px 0;min-width:0}header span{flex:none}header span,p,.carpeta,details{font-size:var(--f-sec);color:var(--txt2)}p{margin:0;overflow-wrap:anywhere}.carpeta{overflow:hidden;text-overflow:ellipsis;white-space:nowrap;user-select:text;margin-left:auto}summary{cursor:pointer;padding:4px 0}summary:focus-visible{outline:2px solid var(--focus-line);outline-offset:2px}
  .pantalla{flex:1;min-height:0;overflow:hidden;font-size:var(--f-base)}.pantalla :global(.xterm){height:100%;padding:4px}.pantalla :global(.xterm-viewport){overscroll-behavior:contain}
</style>
