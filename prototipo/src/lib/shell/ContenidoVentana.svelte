<script lang="ts">
  import Arbol from './Arbol.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { MediaQuery } from 'svelte/reactivity';
  const movil = new MediaQuery('(max-width:720px)');
  import { suave } from '$lib/ui/transicion';
  import { authFde, AVISO_CONSULTOR } from '$lib/estado/authEscritorio.svelte';
  import { usarNavegacion, tareasVisibles, tareasUI } from '$lib/estado';
  import { pasoSiguiente } from '$lib/estado/tareasModelo';

  const { nav, irPestana } = usarNavegacion();
  let { principal = false }: { principal?: boolean } = $props();
  let ancho = $state(0);
  const angosta = $derived(ancho > 0 && ancho <= 560);
  const enTrabajo = $derived(nav.seccion === 'proyectos' || nav.seccion === 'hoy');
  // En escritorio los proyectos se ven en la cuadrícula; la lista lateral queda como menú en móvil.
  const arbolAbierto = $derived(principal && enTrabajo && movil.current && nav.menuMovil);
  function alternarProyectos() {
    if (movil.current) nav.menuMovil = !nav.menuMovil;
    else nav.arbolVisible = !nav.arbolVisible;
  }
  const tareaActual = $derived(tareasVisibles().find(t => t.id === nav.tarea));
  const paso = $derived(pasoSiguiente(tareaActual?.estado ?? 'dormida', nav.pestana === 'diseno' ? 'chat' : nav.pestana as 'chat' | 'fases' | 'diff'));
</script>

{#snippet controlProyectos()}
  {#if principal && movil.current}
    <button class="control-vista icono-vista" data-proyectos aria-label={arbolAbierto ? 'Minimizar proyectos' : 'Expandir proyectos'}
      aria-expanded={arbolAbierto} title="Proyectos" onclick={alternarProyectos}><Icono nombre="panel" /></button>
  {/if}
{/snippet}

<div class="espacio-trabajo" class:arbol-abierto={arbolAbierto} class:columna-unica={angosta} bind:clientWidth={ancho}>
  {#if principal && enTrabajo}<Arbol abierto={arbolAbierto} columnaUnica={angosta} />{/if}
      <main class="app-main" tabindex="-1">
      {#if tareasUI.error && (nav.proyecto || !enTrabajo)}<p class="aviso-datos" role="status">No se pudo actualizar el estado de las tareas. Se conserva lo último que se cargó.</p>{/if}
      <div class="app-content" class:modo-app={enTrabajo || nav.seccion === 'biblioteca'}>

        {#if nav.proyecto}
          {#await import('$lib/modulos/proyecto/Proyecto.svelte')}<p role="status">Abriendo proyecto…</p>{:then modulo}{#key `${nav.proyecto}:${nav.tarea}`}<modulo.default {controlProyectos} />{/key}{:catch}<p transition:suave|global role="alert">No se pudo abrir el proyecto.</p>{/await}
        {:else if nav.seccion === 'entradas'}
          {#if nav.entrada === 'reportes'}
            {#if authFde.usuario?.esFde}{#await import('$lib/modulos/escucha/Escucha.svelte')}<p role="status">Abriendo reportes…</p>{:then modulo}<modulo.default />{:catch}<p transition:suave|global role="alert">No se pudieron abrir los reportes.</p>{/await}{:else}<p role="status">{AVISO_CONSULTOR}</p>{/if}
          {:else}
            {#await import('$lib/modulos/reuniones/Reuniones.svelte')}<p role="status">Abriendo reuniones…</p>{:then modulo}<modulo.default />{:catch}<p transition:suave|global role="alert">No se pudieron abrir las reuniones.</p>{/await}
          {/if}
        {:else if nav.seccion === 'biblioteca'}
          {#await import('$lib/modulos/quimera/Quimera.svelte')}<p role="status">Abriendo biblioteca…</p>{:then modulo}<modulo.default />{:catch}<p transition:suave|global role="alert">No se pudo abrir la biblioteca.</p>{/await}
        {:else if nav.seccion === 'ajustes'}
          {#await import('$lib/modulos/ajustes/Ajustes.svelte')}<p role="status">Abriendo ajustes…</p>{:then modulo}<modulo.default />{:catch}<p transition:suave|global role="alert">No se pudieron abrir los ajustes.</p>{/await}
        {:else}
          {#await import('$lib/modulos/proyecto/Lista.svelte')}<p role="status">Abriendo tareas…</p>{:then modulo}<modulo.default {controlProyectos} />{:catch}<p transition:suave|global role="alert">No se pudieron abrir las tareas.</p>{/await}
        {/if}
      </div>
      {#if nav.proyecto && tareaActual && paso.accion && !(nav.pestana === 'fases' && paso.accion === 'diff')}
        <div class="app-next" class:chat={nav.pestana === 'chat'} role="region" aria-label="Siguiente paso"><span class="pil {tareaActual?.estado ?? 'dormida'}">{paso.titulo}</span><p>{paso.texto}</p><button class="b" onclick={() => irPestana(paso.accion!)}>{paso.etiqueta}</button></div>
      {/if}
      </main>
</div>
<style>
  .espacio-trabajo { display:flex; flex:1; min-width:0; min-height:0; position:relative; }
  .app-main { flex:1; min-width:0; min-height:0; display:flex; flex-direction:column; }
  .columna-unica.arbol-abierto .app-main { display:none; }
  .app-content.modo-app { padding:0; overflow:hidden; }
  .app-next { margin-block-end:var(--reserva-launchpad, 0px); }
  .app-content { display:grid; grid-template-columns:minmax(0,1fr); grid-template-rows:minmax(0,1fr); }
  .app-content > :global(*) { grid-area:1/1; min-width:0; }
  .aviso-datos { flex:none; margin:0; padding:8px 12px; font-size:var(--f-sec); color:var(--atn); background:var(--atnf); }
  @container ventana (max-width:720px) { .app-content { padding:14px; } }
  .app-next { flex:none; display:flex; flex-wrap:wrap; align-items:center; gap:8px; padding:6px 12px; border-top:1px solid var(--linea); background:var(--panel-2); }
  .app-content:has(:global(.aprobacion)) + .app-next.chat { display:none; }
  .app-next p { flex:1; min-width:100px; margin:0; font-size:var(--f-sec); color:var(--txt2); }
</style>
