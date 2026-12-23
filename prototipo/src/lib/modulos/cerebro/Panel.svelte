<script lang="ts">
  import { proyectos, chats, nav, cargarProyectos, irSeccion } from '$lib/estado';
  import BarraHerramientas from '$lib/ui/BarraHerramientas.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import PaginaQuimera from '$lib/ui/pagina/PaginaQuimera.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import VacioPagina from '$lib/ui/pagina/VacioPagina.svelte';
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
  let panelColeccion = $state<{ recargar: () => Promise<boolean> }>();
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
    <input class="buscar-cerebro" type="search" aria-label={`Buscar en ${activa.titulo}`} placeholder="Buscar"
      bind:value={busqueda}
      onkeydown={e => { if (e.key === 'Escape' && busqueda) { e.preventDefault(); e.stopPropagation(); busqueda = ''; } }} />
  {/if}
  {#if !ajustesEquipo}
    <select class="selector-proyecto" aria-label="Proyecto" title={repo || undefined} value={id} disabled={!proyectos.lista.length}
      onchange={e => { elegido = e.currentTarget.value; busqueda = ''; }}>
      {#if !proyectos.lista.length}<option value="">Sin proyectos</option>{/if}
      {#each proyectos.lista as p (p.id)}<option value={p.id}>{p.nombre}</option>{/each}
    </select>
  {/if}
{/snippet}

{#snippet errorProyectos()}
  <VacioPagina frase={proyecto ? `Proyectos sin actualizar${proyectos.error?.mensaje ? ` · ${proyectos.error.mensaje}` : ''}` : `No se pudieron cargar los proyectos${proyectos.error?.mensaje ? ` · ${proyectos.error.mensaje}` : ''}`}>
    {#snippet accion()}<BotonPagina tamano="fila" variante="suave" onclick={cargarProyectos}>Reintentar</BotonPagina>{/snippet}
  </VacioPagina>
{/snippet}

<section class="panel-aplicacion cerebro-panel" aria-label={activa.titulo}>
  {#if coleccion}
    <BarraHerramientas titulo={activa.titulo} />
    <div class="herramientas-cerebro">
      {@render controles()}
      <BotonPagina tamano="fila" variante="discreto" disabled={!repo || !panelColeccion}
        onclick={() => panelColeccion?.recargar()}>Actualizar</BotonPagina>
    </div>
  {/if}
  <div class="espacio">
    {#if proyectos.error && proyecto && !ajustesEquipo}
      <div class="aviso" role="alert">{@render errorProyectos()}</div>
    {/if}
    {#if proyecto && coleccion && repo}
      {#key `${id}:${repo}:${claveProyecto}:${intentoColecciones}`}
        {#await import('./ColeccionesCerebro.svelte')}
          {@render respaldo('Abriendo registros…')}
        {:then modulo}
          {#key coleccion}
            <modulo.default {repo} proyecto={claveProyecto} nombreProyecto={proyecto.nombre} activa={coleccion} {busqueda} bind:this={panelColeccion}
              limpiarBusqueda={() => busqueda = ''} />
          {/key}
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
  <PaginaQuimera etiqueta={activa.titulo}>
    {#if !coleccion}
      <div class="herramientas-cerebro sueltas">{@render controles()}</div>
    {/if}
    {#if cargando}
      <CargaEscritorio mensaje={cargando} />
    {:else if reintentar}
      <VacioPagina frase="No se pudo abrir esta sección">
        {#snippet accion()}<BotonPagina tamano="fila" variante="suave" onclick={reintentar}>Reintentar</BotonPagina>{/snippet}
      </VacioPagina>
    {:else if proyectos.error && !proyecto}
      {@render errorProyectos()}
    {:else}
      <VacioPagina frase={proyecto ? 'Hace falta una carpeta local para consultar sus registros' : 'Abrí o creá un proyecto para consultar sus registros'}>
        {#snippet accion()}<BotonPagina tamano="fila" variante="suave" onclick={() => irSeccion('lista-proyectos')}>Ver proyectos</BotonPagina>{/snippet}
      </VacioPagina>
    {/if}
  </PaginaQuimera>
{/snippet}

<style>
  .herramientas-cerebro {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 10px;
    width: min(100%, 1240px);
    box-sizing: border-box;
    margin-inline: auto;
    padding: 8px clamp(20px, 5cqi, 64px) 8px clamp(20px, 3.6cqi, 48px);
  }
  .herramientas-cerebro.sueltas { padding: 0; }
  .buscar-cerebro {
    box-sizing: border-box;
    width: min(clamp(160px, 28cqi, 240px), 100%);
    min-height: 34px;
    padding: 6px 14px;
    border: 0;
    border-radius: 17px;
    background: var(--hoy-suave);
    color: var(--txt);
    font: 14px var(--sans);
  }
  .selector-proyecto {
    box-sizing: border-box;
    max-width: min(24ch, 100%);
    min-height: 34px;
    padding: 6px 30px 6px 12px;
    border: 0;
    border-radius: 17px;
    background: var(--hoy-suave);
    color: var(--txt);
    font: 14px var(--sans);
  }
  .espacio { flex: 1; display: flex; flex-direction: column; min-height: 0; min-width: 0; overflow: auto; }
  .contenido { flex: 1; min-height: 0; display: flex; flex-direction: column; }
  .aviso { padding: 8px clamp(20px, 5cqi, 64px) 0 clamp(20px, 3.6cqi, 48px); }
</style>
