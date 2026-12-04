<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import { enTauri, servicios } from '$lib/servicios';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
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

<section transition:suave|global={{ soloOpacidad:true }} class="biblioteca vista-escritorio" aria-label="Biblioteca">
  <header class="barra-vista-app">
    <Icono nombre="libro" /><h2 class="titulo-vista-app" title="Casos anteriores, solo visibles para ti">Biblioteca</h2>
    <span class="relleno-vista"></span>
    {#if enTauri()}
      <label class="entrada buscar">
        <Icono nombre="buscar" />
        <input type="search" bind:value={consulta} placeholder="Problema o cliente" aria-label="Buscar en la biblioteca" />
      </label>
    {/if}
  </header>
  <div class="desplazable-vista">
    {#if !enTauri()}
      <EstadoVacio icono="libro" titulo="Solo en la app de escritorio" detalle="La biblioteca vive en tu computadora y no se abre desde el navegador." />
    {:else if busqueda.tipo === 'sin-consulta'}
      <EstadoVacio icono="libro" titulo="Busca un caso anterior por problema o cliente" detalle="Los casos se guardan aquí al cerrar un trabajo con un cliente." />
    {:else if busqueda.tipo === 'buscando'}
      <EstadoVacio tipo="cargando" titulo="Buscando casos parecidos…" />
    {:else if busqueda.tipo === 'error'}
      <EstadoVacio tipo="error" titulo="No se pudo consultar la biblioteca" detalle={busqueda.mensaje} />
    {:else if busqueda.tipo === 'sin-coincidencias'}
      <SinCaso consulta={busqueda.consulta} />
    {:else}
      <h3>Resultados <span class="pildora-vista">{busqueda.casos.length}</span></h3>
        <div class="resultados">
          {#each busqueda.casos as c, i (`${c.k || c.titulo}-${i}`)}
            <div transition:suave={{ lista:busqueda.casos.length }} class="registro">
              <span class="sim" title="Parecido con tu búsqueda"><span class="dato">{formato(c.sim)}</span><span class="bar"><i style:width="{c.sim * 100}%"></i></span></span>
              <span class="t"><strong title={c.titulo}>{c.titulo}</strong><small title={c.meta}>{c.meta}</small></span>
            </div>
          {/each}
        </div>
      <span class="sr-only" role="status">{busqueda.casos.length} {busqueda.casos.length === 1 ? 'resultado' : 'resultados'}</span>
    {/if}
  </div>
</section>

<style>
  .biblioteca { display:flex; flex-direction:column; height:100%; }
  .buscar { flex:1; max-width:26rem; height:32px; min-width:0; border-radius:var(--r-sm); }
  .buscar :global(.ic) { width:15px; height:15px; }
  h3 { display:flex; align-items:center; gap:6px; margin:6px 12px; font-size:var(--f-sec); }
  .resultados { padding-inline:8px; }
  .registro { display:grid; grid-template-columns:auto minmax(0, 1fr); gap:10px; min-height:36px; align-items:center; padding:0 4px; border-bottom:1px solid var(--borde-vista); }
  .t { display:grid; line-height:1.2; min-width:0; }
  .t :is(strong, small) { overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  .t small { color:var(--txt2); font-size:var(--f-etiqueta); }
  .sim { display:grid; gap:2px; width:36px; color:var(--txt2); font:var(--f-sec) var(--mono); }
  .bar { height:2px; border-radius:2px; background:var(--linea2); overflow:hidden; }
  .bar i { display:block; height:100%; background:var(--tinte-vista); }
  @media(any-pointer:coarse) { .buscar { height:44px; } }
</style>
