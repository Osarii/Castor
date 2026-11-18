<script lang="ts">
  import { onMount } from 'svelte';
  import { servicios } from '$lib/servicios';
  import { propuesta, proyectos, nav, buscarProyecto, cargarProyectos } from '$lib/estado';
  import type { Turno } from '$lib/tipos';
  import Propuesta from '$lib/modulos/propuesta/Propuesta.svelte';
  import Ondas from '$lib/ui/Ondas.svelte';
  import Conversacion from './Conversacion.svelte';

  let turnos = $state<Turno[]>([]);
  let sesionInfo = $state<{ cliente: string; meta: string } | null>(null);

  async function cargarTranscripcion() {
    let id: string | null = null;
    let cliente = 'Ferretería El Roble';
    let meta = '16 NOV · 42 MIN · 2 CONTRADICCIONES';

    if (nav.abierto) {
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

    const idFinal = id || 'ferreteria-16nov';
    sesionInfo = { cliente, meta };
    try {
      turnos = await servicios.obtenerTranscripcion(idFinal);
    } catch {
      turnos = [];
    }
  }

  onMount(cargarTranscripcion);

  $effect(() => {
    // Si cambia el proyecto abierto o la propuesta activa, refrescar transcripción
    const _abierto = nav.abierto;
    const _prop = propuesta.datos?.proyecto.id;
    cargarTranscripcion();
  });
</script>

<div class="tablero">
  <h1>Transcripciones</h1>
  <p class="sub">Cuando llega una entrevista, Castor prepara el proyecto por ti.</p>
  <div class="nueva"><Propuesta /></div>

  <h2 class="tit">Sesión inicial · {sesionInfo?.cliente ?? 'Ferretería El Roble'} <span class="mono">{sesionInfo?.meta ?? '16 NOV · 42 MIN · 2 CONTRADICCIONES'}</span></h2>
  <div class="tr">
    <Conversacion {turnos} />
    <div class="lado">
      <div class="blq">
        <div class="blq-cab"><h2>Pistas</h2></div>
        <div class="p"><span class="mono">FDE</span><Ondas pista="fde" semilla={7} n={40} /></div>
        <div class="p"><span class="mono">EMPRESARIO</span><Ondas pista="emp" semilla={13} n={40} /></div>
      </div>
      <div class="blq">
        <div class="blq-cab"><h2>Contradicción</h2><span class="mono abierta">ABIERTA</span></div>
        <p class="pregunta">¿El Excel se actualiza el viernes (03:12) o el miércoles (14:40)?</p>
        <div class="acc"><button class="btn">Vale viernes</button><button class="btn">Vale miércoles</button><button class="btn btn-pri">Preguntar hoy</button></div>
      </div>
    </div>
  </div>
</div>

<style>
  .nueva { margin-top: 28px; }
  .tit { margin: 32px 0 12px; font-size: 18px; display: flex; align-items: baseline; gap: 12px; }
  .tit .mono { color: var(--tx-3); font-weight: 400; }
  .tr { display: grid; grid-template-columns: minmax(0, 1fr) 300px; gap: 12px; }
  .lado { display: flex; flex-direction: column; gap: 12px; }
  .p { display: grid; grid-template-columns: 90px 1fr; gap: 10px; align-items: center; margin-bottom: 8px; }
  .p .mono { color: var(--tx-3); letter-spacing: 0.04em; }
  .abierta { color: var(--ambar) !important; }
  .pregunta { margin: 0 0 12px; color: var(--tx-2); }
  .acc { display: flex; gap: 6px; flex-wrap: wrap; }
</style>
