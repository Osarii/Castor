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
  let error = $state<string | null>(null);
  let turno = 0;

  onMount(async () => {
    try {
      recientes = await servicios.recientesQuimera();
    } catch (e) {
      error = e instanceof Error ? e.message : 'No se pudieron cargar los casos recientes.';
    }
  });

  // Búsqueda reactiva con debounce; descarta respuestas viejas si se sigue escribiendo
  $effect(() => {
    const q = consulta.trim();
    const mio = ++turno;
    if (!q) {
      resultados = null;
      error = null;
      return;
    }
    error = null;
    const temporizador = setTimeout(() => {
      servicios
        .buscarCasos(q)
        .then((r) => {
          if (mio === turno) {
            resultados = r;
            error = null;
          }
        })
        .catch((e) => {
          if (mio === turno) {
            resultados = null;
            error = e instanceof Error ? e.message : 'No se pudo buscar en la biblioteca.';
          }
        });
    }, 300);
    return () => clearTimeout(temporizador);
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
  {:else if error}
    <div class="vacio" role="alert"><span class="circ error-icono"><Icono nombre="alerta" /></span><strong>No se pudo consultar la biblioteca</strong><p>{error}</p></div>
  {:else if resultados && resultados.length === 0}
    <SinCaso consulta={consulta.trim()} />
  {:else if !lista.length}
    <div class="vacio"><span class="circ"><Icono nombre="libro" /></span><strong>La biblioteca está vacía</strong><p>Los casos se guardan aquí al cerrar un trabajo con un cliente.</p></div>
  {:else}
    <div class="grupo-cab"><span class="lbl">{resultados ? `${resultados.length} ${resultados.length === 1 ? 'resultado' : 'resultados'}` : 'Recientes'}</span></div>
    <div class="filas filas-registros">
      {#each lista as c, i (`${c.k || c.titulo}-${i}`)}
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
  .error-icono { color: var(--rojo); }
  .grupo-cab { display: flex; align-items: center; height: 28px; padding: 0 10px; }
  .sim { display: grid; gap: 4px; width: 48px; }
  .bar { height: 3px; border-radius: 2px; background: var(--linea2); overflow: hidden; }
  .bar i { display: block; height: 100%; background: var(--pri); }
</style>
