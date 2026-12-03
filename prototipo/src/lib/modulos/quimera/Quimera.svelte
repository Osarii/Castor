<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import { enTauri, servicios } from '$lib/servicios';
  import Icono from '$lib/ui/Icono.svelte';
  import SinCaso from './SinCaso.svelte';
  import { estadoBusqueda, type RespuestaBusqueda } from './busqueda';

  let consulta = $state('');
  let respuesta = $state<RespuestaBusqueda | null>(null);
  const consultaNormalizada = $derived(consulta.trim());
  const busqueda = $derived(estadoBusqueda(consultaNormalizada, respuesta));

  // Espera a que la persona deje de escribir y descarta respuestas de búsquedas canceladas.
  $effect(() => {
    const q = consultaNormalizada;
    respuesta = null;
    if (!q || !enTauri()) return;
    let vigente = true;
    const temporizador = setTimeout(async () => {
      try {
        const casos = await servicios.buscarCasos(q);
        if (vigente) respuesta = { consulta: q, tipo: 'resultados', casos };
      } catch (error) {
        const mensaje = error instanceof Error ? error.message : 'No se pudo buscar en la biblioteca.';
        if (vigente) respuesta = { consulta: q, tipo: 'error', mensaje };
      }
    }, 300);
    return () => {
      vigente = false;
      clearTimeout(temporizador);
    };
  });

  const formato = (n: number) => n.toFixed(2).replace('.', ',');
</script>

<section transition:suave|global={{ soloOpacidad:true }} class="vista-app">
  <header class="barra-vista">
    <h1>Biblioteca</h1>
    <span class="sub">Casos anteriores, solo visibles para ti</span>
    {#if enTauri()}
      <div class="acciones"><label class="entrada buscar"><Icono nombre="buscar" /><input bind:value={consulta} placeholder="Problema o cliente" aria-label="Buscar en la biblioteca" /></label></div>
    {/if}
  </header>
  <div class="cuerpo-vista">
  {#if !enTauri()}
    <div class="vacio"><span class="circ"><Icono nombre="libro" /></span><strong>Solo en la app de escritorio</strong><p>La biblioteca vive en tu computadora y no se abre desde el navegador.</p></div>
  {:else if busqueda.tipo === 'sin-consulta'}
    <div class="vacio"><span class="circ"><Icono nombre="libro" /></span><strong>Busca un caso anterior por problema o cliente</strong><p>Los casos se guardan aquí al cerrar un trabajo con un cliente.</p></div>
  {:else if busqueda.tipo === 'buscando'}
    <div class="vacio" aria-hidden="true"><span class="circ"><Icono nombre="buscar" /></span><strong>Buscando casos parecidos…</strong></div>
  {:else if busqueda.tipo === 'error'}
    <div class="vacio" role="alert"><span class="circ error-icono"><Icono nombre="alerta" /></span><strong>No se pudo consultar la biblioteca</strong><p>{busqueda.mensaje}</p></div>
  {:else if busqueda.tipo === 'sin-coincidencias'}
    <SinCaso consulta={busqueda.consulta} />
  {:else}
    <div class="grupo-cab"><span class="lbl">{`${busqueda.casos.length} ${busqueda.casos.length === 1 ? 'resultado' : 'resultados'}`}</span></div>
    <div class="filas filas-registros">
      {#each busqueda.casos as c, i (`${c.k || c.titulo}-${i}`)}
        <div transition:suave={{ lista:busqueda.casos.length }} class="fila-lista">
          <span class="sim" title="Parecido con tu búsqueda"><span class="dato">{formato(c.sim)}</span><span class="bar"><i style:width="{c.sim * 100}%"></i></span></span>
          <span class="t"><strong title={c.titulo}>{c.titulo}</strong><small>{c.meta}</small></span>
          <span></span>
        </div>
      {/each}
    </div>
  {/if}
    {#if enTauri()}
      <span class="sr-only" role="status">
        {#if busqueda.tipo === 'buscando'}Buscando casos parecidos…
        {:else if busqueda.tipo === 'sin-coincidencias'}No encontramos un caso parecido
        {:else if busqueda.tipo === 'resultados'}{busqueda.casos.length} {busqueda.casos.length === 1 ? 'resultado' : 'resultados'}
        {/if}
      </span>
    {/if}
  </div>
</section>

<style>
  .barra-vista { flex-wrap:wrap; padding-block:8px; }
  .barra-vista .sub { flex:1 1 180px; white-space:normal; }
  .barra-vista .acciones { flex:1 1 180px; min-width:0; max-width:320px; }
  .buscar { width:100%; min-width:0; min-height:var(--h-control); }
  .buscar :global(.ic) { width: 15px; height: 15px; }
  .error-icono { color: var(--rojo); }
  .grupo-cab { display: flex; align-items: center; height: 28px; padding: 0 10px; }
  .sim { display: grid; gap: 4px; width: 48px; }
  .bar { height: 3px; border-radius: 2px; background: var(--linea2); overflow: hidden; }
  .bar i { display: block; height: 100%; background: var(--pri); }
  @media(pointer:coarse) { .buscar, .buscar input { min-height:44px; } }
</style>
