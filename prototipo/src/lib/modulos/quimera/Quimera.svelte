<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import { onMount } from 'svelte';
  import { enTauri, servicios } from '$lib/servicios';
  import type { Caso } from '$lib/tipos';
  import Icono from '$lib/ui/Icono.svelte';
  import SinCaso from './SinCaso.svelte';

  let consulta = $state('');
  let recientes = $state<Caso[]>([]);
  let resultados = $state<Caso[] | null>(null); // null = sin búsqueda
  let turno = 0;

  onMount(async () => { recientes = await servicios.recientesQuimera(); });

  // Búsqueda reactiva; descarta respuestas viejas si se sigue escribiendo
  $effect(() => {
    const q = consulta.trim();
    const mio = ++turno;
    if (!q) { resultados = null; return; }
    servicios.buscarCasos(q).then((r) => { if (mio === turno) resultados = r; });
  });

  const lista = $derived(resultados ?? recientes);
  const formato = (n: number) => n.toFixed(2).replace('.', ',');
</script>

<section transition:suave|global={{ soloOpacidad:true }} class="vista-app">
  <header class="barra-vista">
    <h1>Biblioteca</h1>
    <span class="sub">Casos anteriores, solo visibles para ti</span>
    {#if enTauri()}
      <div class="acciones"><label class="entrada buscar"><Icono nombre="buscar" /><input bind:value={consulta} placeholder="¿Qué problema tiene el cliente?" aria-label="Buscar en la biblioteca" /></label></div>
    {/if}
  </header>
  <div class="cuerpo-vista">
  {#if !enTauri()}
    <div class="vacio"><span class="circ"><Icono nombre="libro" /></span><strong>Solo en la app de escritorio</strong><p>La biblioteca vive en tu computadora y no se abre desde el navegador.</p></div>
  {:else if resultados && resultados.length === 0}
    <SinCaso consulta={consulta.trim()} />
  {:else if !lista.length}
    <div class="vacio"><span class="circ"><Icono nombre="libro" /></span><strong>La biblioteca está vacía</strong><p>Los casos se guardan aquí al cerrar un trabajo con un cliente.</p></div>
  {:else}
    <div class="grupo-cab"><span class="lbl">{resultados ? `${resultados.length} ${resultados.length === 1 ? 'resultado' : 'resultados'}` : 'Recientes'}</span></div>
    <div class="filas filas-registros">
      {#each lista as c (c.titulo)}
        <div transition:suave={{ lista:lista.length }} class="fila-lista">
          <span class="sim" title="Parecido con tu búsqueda"><span class="dato">{formato(c.sim)}</span><span class="bar"><i style:width="{c.sim * 100}%"></i></span></span>
          <span class="t"><strong title={c.titulo}>{c.titulo}</strong><small>{c.meta}</small></span>
          <span></span>
        </div>
      {/each}
    </div>
  {/if}
  </div>
</section>

<style>
  .buscar { width: min(320px, 40vw); height: var(--h-control); }
  .buscar :global(.ic) { width: 15px; height: 15px; }
  .grupo-cab { display: flex; align-items: center; height: 28px; padding: 0 10px; }
  .sim { display: grid; gap: 4px; width: 48px; }
  .bar { height: 3px; border-radius: 2px; background: var(--linea2); overflow: hidden; }
  .bar i { display: block; height: 100%; background: var(--pri); }
</style>
