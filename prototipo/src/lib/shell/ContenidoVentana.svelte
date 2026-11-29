<script lang="ts">
  import { authFde, AVISO_CONSULTOR } from '$lib/estado/authEscritorio.svelte';
  import { usarNavegacion, tareasVisibles, tareasUI } from '$lib/estado';
  import { pasoSiguiente } from '$lib/estado/tareasModelo';
  import { tick } from 'svelte';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  const { nav, irPestana } = usarNavegacion();
  const tareaActual = $derived(tareasVisibles().find(t => t.id === nav.tarea));
  const paso = $derived(pasoSiguiente(tareaActual?.estado ?? 'dormida', nav.pestana === 'diseno' ? 'chat' : nav.pestana as 'chat' | 'fases' | 'diff'));
  let contenido = $state<HTMLDivElement>();
  let vistaAnterior = '';
  $effect(() => {
    const vista = [nav.seccion, nav.proyecto, nav.tarea, nav.pestana, nav.entrada].join(':');
    if (!vistaAnterior || vistaAnterior === vista) { vistaAnterior = vista; return; }
    vistaAnterior = vista;
    if (movimientoReducido()) return;
    void tick().then(() => {
      contenido?.animate(
        [{ transform:'translateY(5px)', opacity:.72 }, { transform:'none', opacity:1 }],
        { duration:170, easing:'cubic-bezier(.2,.8,.2,1)' },
      );
    });
  });
</script>
      <main class="app-main" tabindex="-1">
      {#if tareasUI.error}<p class="aviso-datos" role="status">No se pudo actualizar el estado de las tareas. Se conserva lo último que se cargó.</p>{/if}
      <div class="app-content" bind:this={contenido}>
        {#if nav.proyecto}
          {#await import('$lib/modulos/proyecto/Proyecto.svelte')}<p role="status">Abriendo proyecto…</p>{:then modulo}{#key `${nav.proyecto}:${nav.tarea}`}<modulo.default />{/key}{:catch}<p role="alert">No se pudo abrir el proyecto.</p>{/await}
        {:else if nav.seccion === 'hoy'}
          {#await import('$lib/modulos/proyecto/Lista.svelte')}<p role="status">Abriendo tareas…</p>{:then modulo}<modulo.default />{:catch}<p role="alert">No se pudieron abrir las tareas.</p>{/await}
        {:else if nav.seccion === 'entradas'}
          {#if nav.entrada === 'reportes'}
            {#if authFde.usuario?.esFde}{#await import('$lib/modulos/escucha/Escucha.svelte')}<p role="status">Abriendo reportes…</p>{:then modulo}<modulo.default />{:catch}<p role="alert">No se pudieron abrir los reportes.</p>{/await}{:else}<p role="status">{AVISO_CONSULTOR}</p>{/if}
          {:else}
            {#await import('$lib/modulos/reuniones/Reuniones.svelte')}<p role="status">Abriendo reuniones…</p>{:then modulo}<modulo.default />{:catch}<p role="alert">No se pudieron abrir las reuniones.</p>{/await}
          {/if}
        {:else if nav.seccion === 'biblioteca'}
          {#await import('$lib/modulos/quimera/Quimera.svelte')}<p role="status">Abriendo biblioteca…</p>{:then modulo}<modulo.default />{:catch}<p role="alert">No se pudo abrir la biblioteca.</p>{/await}
        {:else if nav.seccion === 'ajustes'}
          {#await import('$lib/modulos/ajustes/Ajustes.svelte')}<p role="status">Abriendo ajustes…</p>{:then modulo}<modulo.default />{:catch}<p role="alert">No se pudieron abrir los ajustes.</p>{/await}
        {:else}
          {#await import('$lib/modulos/proyecto/Lista.svelte')}<p role="status">Abriendo tareas…</p>{:then modulo}<modulo.default />{:catch}<p role="alert">No se pudieron abrir las tareas.</p>{/await}
        {/if}
      </div>
      {#if nav.proyecto && tareaActual && paso.accion}
        <div class="app-next" role="region" aria-label="Siguiente paso"><span class="pil {tareaActual?.estado ?? 'dormida'}">{paso.titulo}</span><p>{paso.texto}</p><button class="b" onclick={() => irPestana(paso.accion!)}>{paso.etiqueta}</button></div>
      {/if}
      </main>
<style>
  .aviso-datos { flex:none; margin:0; padding:8px 12px; font-size:var(--f-sec); color:var(--atn); background:var(--atnf); }
  @container ventana (max-width:720px) { .app-content { padding:14px; } }
  .app-next { flex:none; display:flex; flex-wrap:wrap; align-items:center; gap:8px; padding:6px 12px; border-top:1px solid var(--linea); background:var(--panel-2); }
  .app-next p { flex:1; min-width:100px; margin:0; font-size:var(--f-sec); color:var(--txt2); }
</style>
