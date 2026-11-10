<script>
  import { textoSeguro } from '../universo/terminal.js';
  import { onMount } from 'svelte';
  import { Terminal } from '@xterm/xterm';
  import '@xterm/xterm/css/xterm.css';
  let { texto = '', id } = $props();
  let container;
  let terminal;
  let frame;
  let lastId = '';
  let previous = '';
  // V2: la entrada necesitará un comando validado por Fiber; no hay canal de escritura en V1.
  onMount(() => {
    terminal = new Terminal({ disableStdin: true, convertEol: true, rows: 12, cols: 30, scrollback: 1000, fontSize: 12, fontFamily: 'monospace', theme: { background: '#08090a', foreground: '#e6e8ee' } });
    terminal.open(container); flush();
    const canvas = document.createElement('canvas').getContext('2d');
    canvas.font = '12px monospace';
    const anchoCelda = canvas.measureText('W').width;
    const resize = new ResizeObserver(() => terminal?.resize(Math.max(12, Math.floor((container.clientWidth - 20) / anchoCelda)), 12));
    resize.observe(container);
    return () => { resize.disconnect(); cancelAnimationFrame(frame); terminal.dispose(); terminal = null; };
  });
  function flush() {
    if (!terminal) return;
    if (lastId !== id || !texto.startsWith(previous)) { terminal.reset(); previous = ''; lastId = id; }
    // Quitar secuencias de control: el contenido de agentes es dato no confiable.
    const clean = textoSeguro(texto.slice(previous.length));
    terminal.write(clean); previous = texto;
  }
  $effect(() => { texto; id; cancelAnimationFrame(frame); frame = requestAnimationFrame(flush); });
</script>
<div class="terminal-panel"><p>Solo lectura · eventos y salida guardada en recibos de Fiber</p><div bind:this={container} role="region" aria-label="Salida del agente, solo lectura"></div>
{#if !texto}<p>No hay salida registrada para este agente.</p>{/if}</div>
