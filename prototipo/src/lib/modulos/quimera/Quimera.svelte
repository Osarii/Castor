<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import { enTauri, servicios } from '$lib/servicios';
  import PaginaPanel from '$lib/ui/PaginaPanel.svelte';
  import BarraAcciones from '$lib/ui/BarraAcciones.svelte';
  import SeccionPanel from '$lib/ui/SeccionPanel.svelte';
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

{#snippet barraBusqueda()}
  <BarraAcciones etiqueta="Búsqueda de casos">
    <label class="entrada buscar">
      <Icono nombre="buscar" />
      <input type="search" bind:value={consulta} placeholder="Problema o cliente" aria-label="Buscar en la biblioteca" />
    </label>
  </BarraAcciones>
{/snippet}

<div transition:suave|global={{ soloOpacidad:true }} class="biblioteca">
  <PaginaPanel titulo="Biblioteca" detalle="Casos anteriores, solo visibles para ti" icono="libro" barra={enTauri() ? barraBusqueda : undefined}>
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
      <SeccionPanel titulo="Resultados" detalle={`${busqueda.casos.length} ${busqueda.casos.length === 1 ? 'resultado' : 'resultados'}`}>
        <div class="filas filas-registros">
          {#each busqueda.casos as c, i (`${c.k || c.titulo}-${i}`)}
            <div transition:suave={{ lista:busqueda.casos.length }} class="fila-lista">
              <span class="sim" title="Parecido con tu búsqueda"><span class="dato">{formato(c.sim)}</span><span class="bar"><i style:width="{c.sim * 100}%"></i></span></span>
              <span class="t"><strong title={c.titulo}>{c.titulo}</strong><small>{c.meta}</small></span>
            </div>
          {/each}
        </div>
      </SeccionPanel>
      <span class="sr-only" role="status">{busqueda.casos.length} {busqueda.casos.length === 1 ? 'resultado' : 'resultados'}</span>
    {/if}
  </PaginaPanel>
</div>

<style>
  :global(.app-content) > .biblioteca { height:calc(100% + 42px); margin:-18px -24px -24px; }
  .buscar { flex:1 1 15rem; max-width:32rem; }
  .buscar :global(.ic) { width:15px; height:15px; }
  .fila-lista { grid-template-columns: auto minmax(0, 1fr); }
  .t :is(strong, small) { white-space:normal; overflow-wrap:anywhere; }
  @container ventana (max-width:720px) { :global(.app-content) > .biblioteca { margin:-14px; height:calc(100% + 28px); } }
  @media (max-width:720px) { :global(.app-content) > .biblioteca { margin:-14px; height:calc(100% + 28px); } }
  .sim { display: grid; gap: 4px; width: 48px; }
  .bar { height: 3px; border-radius: 2px; background: var(--linea2); overflow: hidden; }
  .bar i { display: block; height: 100%; background: var(--pri); }
  @media(pointer:coarse) { .buscar, .buscar input { min-height:44px; } }
</style>
