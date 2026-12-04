<script lang="ts">
  import BarraAcciones from '$lib/ui/BarraAcciones.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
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
  <header>
    <BarraAcciones etiqueta="Estado de la terminal">
      <span role="status">{error ? 'Error' : finalizada ? 'Proceso terminado' : sesion ? 'En ejecución · Entrada manual' : 'Abriendo'}</span>
      {#snippet acciones()}
        {#if sesion}
          <details use:plegable>
            <summary>{sesion.cli ? 'Carpeta, CLI y ayuda' : 'Carpeta de la sesión'}</summary>
            <p><code>{sesion.carpeta}</code></p>
            {#if sesion.cli}<p>CLI: <code>{sesion.cli}</code> (<code>QUIMERA_CLI</code>). Para iniciar sesión: <code>{sesion.titulo.startsWith('Claude ·') ? 'claude auth login' : 'codex login'}</code>. {sesion.titulo.startsWith('Claude ·') ? 'Claude puede compartir el llavero del sistema; la carpeta separa su configuración de archivo.' : ''}</p>{/if}
          </details>
        {/if}
      {/snippet}
    </BarraAcciones>
    {#if !sesion && !error}<EstadoVacio tipo="cargando" titulo="Abriendo terminal…" />{/if}
    {#if error}
      <EstadoVacio tipo="error" titulo="No se pudo completar la sesión" detalle={error}>
        {#if finalizada}<button class="b" onclick={iniciar}>Reintentar</button>{/if}
      </EstadoVacio>
    {/if}
  </header>
  <div class="pantalla" bind:this={host}></div>
</section>
<style>
  .sesion{display:flex;flex-direction:column;min-height:0;height:100%;gap:6px;background:var(--panel);color:var(--txt)}.sesion[hidden]{display:none}
  header { display:grid; gap:var(--s2); padding:var(--s2) var(--s3); border-bottom:1px solid var(--linea); min-width:0; }
  header span, p, details { font-size:var(--f-sec); color:var(--txt2); }
  details { max-width: min(40rem, 100%); max-height: 8rem; overflow: auto; padding-inline: var(--s1); }
  summary { padding:var(--s1) 0; align-content:center; }
  summary:focus-visible { outline-offset:-2px; }
  p { margin:var(--s1) 0 0; overflow-wrap:anywhere; user-select:text; }
  .pantalla{flex:1;min-height:0;overflow:hidden;font-size:var(--f-base)}.pantalla :global(.xterm){height:100%;padding:4px}.pantalla :global(.xterm-viewport){overscroll-behavior:contain}
</style>
