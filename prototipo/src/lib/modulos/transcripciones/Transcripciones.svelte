<script lang="ts">
  import { untrack } from 'svelte';
  import { usarNavegacion } from '$lib/estado/navegacion.svelte';
  import { servicios } from '$lib/servicios';
  import { propuesta, proyectos, buscarProyecto, cargarProyectos } from '$lib/estado';
  import { plegable } from '$lib/ui/transicion';
  import Icono from '$lib/ui/Icono.svelte';
  import Propuesta from '$lib/modulos/propuesta/Propuesta.svelte';
  import type { Turno } from '$lib/tipos';
  import Conversacion from './Conversacion.svelte';
  import { resumirContradicciones } from './contradicciones';

  const { nav } = usarNavegacion();
  let { sesionId, embebida = false }: { sesionId?: string; embebida?: boolean } = $props();
  let carga = $state<ReturnType<typeof cargarTranscripcion>>();

  async function cargarTranscripcion() {
    let id: string | null = sesionId ?? null;
    let cliente = '';
    let meta = '';

    if (!id && nav.abierto) {
      const p = buscarProyecto(nav.abierto);
      if (p) {
        id = p.sesion_id ?? (p.id.startsWith('proy-') ? p.id.slice(5) : p.id);
        cliente = p.nombre;
        meta = p.subtitulo || p.estadoTexto;
      }
    }

    if (!id && !propuesta.datos && !proyectos.lista.length && !proyectos.cargado) {
      await cargarProyectos();
    }

    if (!id && propuesta.datos) {
      id = propuesta.datos.proyecto.sesion_id ?? propuesta.datos.proyecto.id;
      cliente = propuesta.datos.transcripcion;
      meta = propuesta.datos.cuando;
    }

    if (!id && proyectos.lista.length > 0) {
      const p = proyectos.lista[0];
      id = p.sesion_id ?? (p.id.startsWith('proy-') ? p.id.slice(5) : p.id);
      cliente = p.nombre;
      meta = p.subtitulo || p.estadoTexto;
    }

    if (!id) {
      const [primera] = await servicios.listarReuniones();
      if (primera?.id) {
        id = primera.id;
        cliente = primera.cliente;
        meta = `${primera.cuando} · ${primera.hora}`;
      }
    }

    if (!id) return null;
    return { cliente, meta, turnos: await servicios.obtenerTranscripcion(id) };
  }

  function recargar() {
    carga = cargarTranscripcion();
  }

  $effect(() => {
    // Una sesión explícita se mantiene al cambiar el proyecto o la propuesta global.
    if (!sesionId) {
      void nav.abierto;
      void propuesta.datos?.proyecto.id;
      void proyectos.lista[0]?.id;
    }
    untrack(recargar);
  });
</script>

{#snippet puntos(turnos: Turno[])}
  <ul class="puntos">
    {#each turnos as t}
      <li><span class="mono">{t.t}</span> «{t.texto}»</li>
    {/each}
  </ul>
{/snippet}

{#snippet cargando()}
  <p class="estado" role="status">Cargando transcripción…</p>
{/snippet}

<div class:tablero={!embebida}>
  {#if !embebida}
    <h1>Transcripciones</h1>
    <div class="nueva"><Propuesta /></div>
  {/if}

  {#if !carga}
    {@render cargando()}
  {:else}
    {#await carga}
      {@render cargando()}
    {:then sesion}
      {#if sesion}
        {#if !embebida && sesion.cliente}
          <h2 class="tit">{sesion.cliente} <span class="mono">{sesion.meta}</span></h2>
        {/if}
        {#if sesion.turnos.length}
          {@const { choques, etiqueta } = resumirContradicciones(sesion.turnos)}
          <div class="tr">
            {#if choques.length}
              <details class="tarjeta contradicciones estrecha" use:plegable>
                <summary><span class="pil necesita">{etiqueta}</span></summary>
                {@render puntos(choques)}
              </details>
            {:else}
              <p class="estrecha sin-contradicciones"><span class="pil hecha">{etiqueta}</span></p>
            {/if}
            <Conversacion turnos={sesion.turnos} />
            <aside class="tarjeta contradicciones ancha" aria-label="Contradicciones">
              <span class="pil" class:necesita={choques.length > 0} class:hecha={!choques.length}>{etiqueta}</span>
              {#if choques.length}{@render puntos(choques)}{/if}
            </aside>
          </div>
        {:else}
          <p class="estado" role="status">Esta transcripción todavía no tiene turnos.</p>
        {/if}
      {:else}
        <p class="estado" role="status">Aún no hay transcripciones. Aparecen cuando llega una sesión.</p>
      {/if}
    {:catch}
      <div class="banda">
        <Icono nombre="alerta" />
        <p class="tx" role="alert">No se pudo cargar esta transcripción.</p>
        <button type="button" class="b" onclick={recargar}>Reintentar</button>
      </div>
    {/await}
  {/if}
</div>

<style>
  .nueva { margin-block: 16px; }
  .nueva:empty { display: none; }
  .tit { display: flex; flex-wrap: wrap; align-items: baseline; gap: 8px; margin: 16px 0 12px; font-size: 1.125rem; }
  .tit .mono { color: var(--txt2); font-weight: 400; }
  .tr { display: grid; grid-template-columns: minmax(0, 1fr); gap: 12px; align-items: start; }
  .contradicciones { min-width: 0; padding: 12px; overflow-wrap: anywhere; }
  summary { cursor: pointer; }
  .sin-contradicciones { margin: 0; }
  .puntos { margin: 8px 0 0; padding-inline-start: 20px; color: var(--txt2); }
  .puntos li + li { margin-top: 8px; }
  .estado { margin: 0; padding: 12px; color: var(--txt2); }
  .banda { flex-wrap: wrap; }
  .banda p { margin: 0; }
  .ancha { display: none; }

  @container ventana (width > 720px) {
    .tr { grid-template-columns: minmax(0, 1fr) 260px; }
    .ancha { display: block; }
    .estrecha { display: none; }
  }
</style>
