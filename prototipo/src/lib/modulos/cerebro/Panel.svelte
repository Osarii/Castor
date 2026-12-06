<script lang="ts">
  import { proyectos, chats, nav, cargarProyectos, irSeccion } from '$lib/estado';
  import Icono from '$lib/ui/Icono.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import { plegable } from '$lib/ui/transicion';
  import BarraHerramientas from '$lib/ui/BarraHerramientas.svelte';
  import PaginaHerramienta from '$lib/ui/pagina/PaginaHerramienta.svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import './cerebro.css';
  import { repositorioProyecto } from './modelo';

  const secciones = {
    cerebro: { id: 'Memoria', titulo: 'Memorias' },
    preguntas: { id: 'Preguntas', titulo: 'Preguntas' },
    // Oculto hasta que el motor lo use para los agentes (ver brief 12).
    integracion: { id: 'Veredicto', titulo: 'Integración de fases' },
    cupos: { id: 'Cupos', titulo: 'Cupos y modelos' },
    presupuesto: { id: 'Gasto', titulo: 'Presupuesto' },
  } as const;
  const activa = $derived(secciones[nav.seccion as keyof typeof secciones] ?? secciones.cerebro);
  let busqueda = $state(''), intento = $state(0), intentoColecciones = $state(0);
  let elegido = $state('');
  const id = $derived([elegido, nav.proyecto].find(id => proyectos.lista.some(p => p.id === id)) || proyectos.lista[0]?.id || '');
  const proyecto = $derived(proyectos.lista.find(p => p.id === id));
  const repo = $derived(repositorioProyecto(proyecto, chats.contextos[id]?.repo));
  const claveProyecto = $derived(proyecto?.trabajo_id || id);
  const ajustesEquipo = $derived(activa.id === 'Cupos' || activa.id === 'Gasto');
  const coleccion = $derived(activa.id === 'Memoria' || activa.id === 'Preguntas' ? activa.id : null);

</script>

{#snippet controles()}
  {#if coleccion}
    <label class="buscar"><Icono nombre="buscar" />
      <input type="search" aria-label={`Buscar en ${activa.titulo}`} placeholder="Buscar en los registros"
        bind:value={busqueda}
        onkeydown={e => { if (e.key === 'Escape' && busqueda) { e.preventDefault(); e.stopPropagation(); busqueda = ''; } }} />
    </label>
  {/if}
  {#if !ajustesEquipo}
    <select class="control-vista selector" aria-label="Proyecto" title={repo || undefined} value={id} disabled={!proyectos.lista.length}
      onchange={e => { elegido = e.currentTarget.value; busqueda = ''; }}>
      {#if !proyectos.lista.length}<option value="">Sin proyectos</option>{/if}
      {#each proyectos.lista as p (p.id)}<option value={p.id}>{p.nombre}</option>{/each}
    </select>
  {/if}
{/snippet}

{#snippet errorProyectos()}
  <EstadoVacio tipo="error" titulo={proyecto ? 'Proyectos sin actualizar' : 'No se pudieron cargar los proyectos'} detalle={proyectos.error?.mensaje}>
    <button class="b control-vista" onclick={cargarProyectos}>Reintentar</button>
  </EstadoVacio>
{/snippet}

<section class="panel-aplicacion cerebro-panel vista-escritorio" aria-label={activa.titulo}>
  {#if coleccion}
    <BarraHerramientas titulo={activa.titulo} subtitulo={proyecto?.nombre}>
      {@render controles()}
      <details class="popover-vista" use:plegable={{ popover: true }}>
        <summary class="control-vista icono-vista" aria-label="Carpeta y fuente de los datos" title="Carpeta y fuente de los datos"><Icono nombre="alerta" /></summary>
        <div class="contenido-popover-vista">
          {#if repo}<p><code>{repo}</code></p>{/if}
          <p>Los datos son de la carpeta local del proyecto seleccionado.</p>
        </div>
      </details>
    </BarraHerramientas>
  {/if}
  <div class="espacio">
    {#if proyectos.error && proyecto && !ajustesEquipo}
      <div class="aviso">{@render errorProyectos()}</div>
    {/if}
    {#if proyecto && coleccion && repo}
      {#key `${id}:${repo}:${claveProyecto}:${intentoColecciones}`}
        {#await import('./ColeccionesCerebro.svelte')}
          {@render respaldo('Abriendo colecciones…')}
        {:then modulo}
          <modulo.default {repo} proyecto={claveProyecto} activa={coleccion} {busqueda} {controles}
            limpiarBusqueda={() => busqueda = ''} />
        {:catch}
          {@render respaldo(undefined, () => intentoColecciones++)}
        {/await}
      {/key}
    {:else}
      {#key `${activa.id}:${repo}:${id}:${intento}`}
        <div class="contenido">
          {#if ajustesEquipo}
            {#await import('./Cupos.svelte')}
              {@render respaldo('Cargando reglas…')}
            {:then modulo}
              <modulo.default vista={activa.id === 'Gasto' ? 'gasto' : 'cupos'} {controles} />
            {:catch}
              {@render respaldo(undefined, () => intento++)}
            {/await}
          {:else if repo && activa.id === 'Veredicto'}
            {#await import('./SeleccionVeredicto.svelte')}
              {@render respaldo('Cargando fases…')}
            {:then modulo}
              <modulo.default proyectoId={id} {controles} />
            {:catch}
              {@render respaldo(undefined, () => intento++)}
            {/await}
          {:else}
            {@render respaldo(!proyectos.cargado && !proyectos.error && !proyecto ? 'Cargando proyectos…' : undefined)}
          {/if}
        </div>
      {/key}
    {/if}
  </div>
</section>

{#snippet respaldo(cargando?: string, reintentar?: () => void)}
  {#snippet contenido()}
    {#if cargando}
      <CargaEscritorio mensaje={cargando} />
    {:else if reintentar}
      <EstadoVacio tipo="error" titulo="No se pudo abrir esta sección">
        <button class="b control-vista" onclick={reintentar}>Reintentar</button>
      </EstadoVacio>
    {:else if proyectos.error && !proyecto}
      {@render errorProyectos()}
    {:else}
      <EstadoVacio titulo={proyecto ? 'Hace falta una carpeta local' : 'Abre o crea un proyecto para consultar sus registros'} icono="maletin">
        <button class="b control-vista" onclick={() => irSeccion('lista-proyectos')}>Ver proyectos</button>
      </EstadoVacio>
    {/if}
  {/snippet}
  {#if coleccion}
    <div class="inspector-escritorio">{@render contenido()}</div>
  {:else}
    <PaginaHerramienta titulo={activa.titulo} descripcion="Consulta los datos disponibles para esta herramienta." {controles}>
      <Tarjeta>{@render contenido()}</Tarjeta>
    </PaginaHerramienta>
  {/if}
{/snippet}

<style>
  .selector { max-width:min(20ch, 100%); }
  .buscar { display:flex; align-items:center; gap:6px; padding:0 7px; border:1px solid var(--linea2); border-radius:var(--r-control); background:var(--campo); }
  .buscar input { min-height:30px; width:min(25ch, 100%); min-width:0; border:0; background:transparent; color:var(--txt); font:inherit; }
  .espacio { flex:1; display:flex; flex-direction:column; min-height:0; min-width:0; overflow:auto; }
  .contenido { flex:1; }
  .aviso { padding:8px; }
</style>
