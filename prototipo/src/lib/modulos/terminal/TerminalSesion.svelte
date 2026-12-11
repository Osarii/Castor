<script lang="ts">
  import EtiquetaRodante from '$lib/ui/botones/EtiquetaRodante.svelte';
  import { relleno } from '$lib/ui/movimiento';
  import Icono from '$lib/ui/Icono.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import { onMount, tick } from 'svelte';
  import { plegable } from '$lib/ui/transicion';
  import '@xterm/xterm/css/xterm.css';
  import { montarSesion } from './sesion';
  import { gestoHumano, type SolicitudTerminal, type TerminalAbierta } from './modelo';
  import { entradaComando } from './comandoTerminalModelo';

  let { solicitud, visible, alEstado = () => {} }: { solicitud: SolicitudTerminal; visible: boolean; alEstado?: (estado: string, abierta?: TerminalAbierta) => void } = $props();
  let host: HTMLDivElement;
  let sesion = $state<TerminalAbierta | null>(null);
  let error = $state('');
  let finalizada = $state(false);
  let mostrarComando = $state(false), comando = $state('');
  let campoComando = $state<HTMLInputElement>();
  let controlador = $state<ReturnType<typeof montarSesion>>();
  $effect(() => controlador?.actualizarVisibilidad(visible));
  $effect(() => {
    if (visible && sesion && mostrarComando) void tick().then(() => campoComando?.focus());
  });

  function iniciar(evento?: MouseEvent) {
    if (evento && !gestoHumano(evento)) return;
    controlador?.destruir(); controlador = undefined;
    sesion = null; error = ''; finalizada = false;
    alEstado('Abriendo');
    try {
      controlador = montarSesion(host, solicitud, {
        alAbrir: abierta => { sesion = abierta; alEstado('En ejecución', abierta); },
        alError: mensaje => { error = mensaje; alEstado('Error'); },
        alFinalizar: () => { finalizada = true; alEstado(error ? 'Error' : 'Terminada'); },
      });
      controlador.actualizarVisibilidad(visible);
    } catch (e) { error = String(e); finalizada = true; alEstado('Error'); }
  }
  onMount(() => {
    comando = solicitud.comando || '';
    mostrarComando = !!comando;
    iniciar();
    return () => controlador?.destruir();
  });
</script>

<section class="sesion" hidden={!visible} aria-label={sesion?.titulo ?? 'Abriendo terminal'}>
  <header class="barra-vista-app">
    <span class="pildora-vista" role="status">
      <span class="indicador" class:ejecutando={sesion && !finalizada && !error}></span>
      {error ? 'Error' : finalizada ? 'Proceso terminado' : sesion ? 'En ejecución · Entrada manual' : 'Abriendo'}
    </span>
    <span class="relleno-vista"></span>
    {#if error && finalizada}<button class="control-vista primaria-vista" use:relleno onclick={iniciar}><EtiquetaRodante>Reintentar</EtiquetaRodante></button>{/if}
    {#if sesion}
      <details class="popover-vista" use:plegable={{ popover:true }}>
        <summary class="control-vista icono-vista" aria-label={sesion.cli ? 'Carpeta, CLI y ayuda' : 'Carpeta de la sesión'} title={sesion.cli ? 'Carpeta, CLI y ayuda' : 'Carpeta de la sesión'}><Icono nombre="alerta" /></summary>
        <div class="contenido-popover-vista">
          <p><code>{sesion.carpeta}</code></p>
          {#if sesion.cli}<p>CLI: <code>{sesion.cli}</code> (<code>QUIMERA_CLI</code>). Para iniciar sesión: <code>{sesion.titulo.startsWith('Claude ·') ? 'claude auth login' : 'codex login'}</code>. {sesion.titulo.startsWith('Claude ·') ? 'Claude puede compartir el llavero del sistema; la carpeta separa su configuración de archivo.' : ''}</p>{/if}
        </div>
      </details>
    {/if}
  </header>
  {#if error}<EstadoVacio tipo="error" titulo="No se pudo completar la sesión" detalle={error} />{/if}
  {#if mostrarComando && sesion && !finalizada && !error}
    <div class="comando">
      <label>Comando preparado <input class="control-vista" bind:this={campoComando} bind:value={comando} spellcheck="false" /></label>
      <button class="control-vista" disabled={!entradaComando(comando)}
        onclick={e => { if (controlador?.ejecutarComando(e, comando)) mostrarComando = false; }}>Ejecutar comando</button>
    </div>
  {/if}
  <div class="cuerpo">
    <div class="pantalla" bind:this={host}></div>
  </div>
</section>
<style>
  .sesion { display:flex; flex-direction:column; min-height:0; height:100%; }
  .sesion[hidden] { display:none; }
  .indicador { width:6px; height:6px; border-radius:50%; background:var(--txt3); }
  .indicador.ejecutando { background:var(--txt2); }
  .comando { display:flex; gap:8px; padding:6px 8px; border-bottom:1px solid var(--linea); }
  .comando label { display:flex; flex:1; align-items:center; gap:8px; min-width:0; }
  .comando input { flex:1; min-width:0; font-family:monospace; }
  .cuerpo {
    flex:1;
    min-height:0;
    min-width:0;
    padding:4px 8px 6px;
  }
  .pantalla { height:100%; background:var(--panel); overflow:hidden; font-size:var(--f-base); }
  .pantalla:has(:global(.xterm-helper-textarea:focus-visible)) { outline:2px solid var(--focus-line); }
  .pantalla :global(.xterm) { height:100%; padding:2px; }
  .pantalla :global(.xterm-viewport) { overscroll-behavior:contain; }
</style>
