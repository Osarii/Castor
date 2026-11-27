<script lang="ts">
  import { usarNavegacion } from '$lib/estado/navegacion.svelte';
  const { nav } = usarNavegacion();

  import { onMount } from 'svelte';
  import { servicios } from '$lib/servicios';
  import { propuesta, proyectos, buscarProyecto, cargarProyectos } from '$lib/estado';
  import type { Turno } from '$lib/tipos';
  import Propuesta from '$lib/modulos/propuesta/Propuesta.svelte';
  import Conversacion from './Conversacion.svelte';
  let { sesionId, embebida = false }: { sesionId?: string; embebida?: boolean } = $props();

  let turnos = $state<Turno[]>([]);
  const choques = $derived(turnos.filter((t) => t.choque));
  let sesionInfo = $state<{ cliente: string; meta: string } | null>(null);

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

    if (!id && !proyectos.cargado) {
      await cargarProyectos();
      if (propuesta.datos) {
        id = propuesta.datos.proyecto.sesion_id ?? propuesta.datos.proyecto.id;
        cliente = propuesta.datos.transcripcion;
        meta = propuesta.datos.cuando;
      } else if (proyectos.lista.length > 0) {
        const p = proyectos.lista[0];
        id = p.sesion_id ?? (p.id.startsWith('proy-') ? p.id.slice(5) : p.id);
        cliente = p.nombre;
        meta = p.subtitulo || p.estadoTexto;
      }
    }

    if (!id) {
      try {
        const reus = await servicios.listarReuniones();
        if (reus.length > 0 && reus[0].id) {
          id = reus[0].id;
          cliente = reus[0].cliente;
          meta = `${reus[0].cuando} · ${reus[0].hora}`;
        }
      } catch {
        // Ignora fallo de red al listar reuniones
      }
    }

    if (!id) {
      sesionInfo = null;
      turnos = [];
      return;
    }
    sesionInfo = { cliente, meta };
    try {
      turnos = await servicios.obtenerTranscripcion(id);
    } catch {
      turnos = [];
    }
  }

  onMount(cargarTranscripcion);

  $effect(() => {
    // Si cambia el proyecto abierto o la propuesta activa, refrescar transcripción
    const _abierto = nav.abierto;
    const _sesion = sesionId;
    const _prop = propuesta.datos?.proyecto.id;
    cargarTranscripcion();
  });
</script>

<div class:tablero={!embebida}>
  <h1>Transcripciones</h1>
  <p class="sub">Cuando llega una entrevista, Quimera prepara el proyecto por ti.</p>
  <div class="nueva"><Propuesta /></div>

  {#if sesionInfo}
    <h2 class="tit">Sesión · {sesionInfo.cliente} <span class="mono">{sesionInfo.meta}</span></h2>
    <div class="tr">
      <Conversacion {turnos} />
      <div class="lado">
        <div class="blq">
          <div class="blq-cab"><h2>Contradicciones</h2><span class="mono" class:abierta={choques.length}>{choques.length ? `${choques.length} TURNOS` : 'NINGUNA'}</span></div>
          {#each choques as t, i (i)}
            <p class="pregunta"><span class="mono">{t.t}</span> «{t.texto}»</p>
          {:else}
            <p class="pregunta">El servidor no marcó contradicciones en esta sesión.</p>
          {/each}
        </div>
      </div>
    </div>
  {:else}
    <p class="sub">Aún no hay transcripciones. Aparecen cuando llega una sesión.</p>
  {/if}
</div>

<style>
  .nueva { margin-top: 28px; }
  .tit { margin: 32px 0 12px; font-size: 1.125rem; display: flex; align-items: baseline; gap: 12px; }
  .tit .mono { color: var(--txt3); font-weight: 400; }
  .tr { display: grid; grid-template-columns: minmax(0, 1fr) 300px; gap: 12px; }
  .lado { display: flex; flex-direction: column; gap: 12px; }
  .abierta { color: var(--atn) !important; }
  .pregunta { margin: 0 0 12px; color: var(--txt2); }
</style>
