<script lang="ts">
  import { estadoVisualTrabajo } from './trabajosVistaModelo';
  import { plegable } from '$lib/ui/transicion';
  import {
    aceptarTrabajoActual,
    actualizarSeguimiento,
    cargarCorridas,
    detenerSeguimiento,
    estaEnLinea,
    fiber,
    iniciarSeguimiento,
    renombrarTrabajoActual,
    trabajos,
    trabajoSeleccionado,
  } from '$lib/estado';
  import Icono from '$lib/ui/Icono.svelte';
  import {
    etiquetaEmpresario,
    etiquetaEstadoLanzamiento,
    etiquetaEstadoTrabajo,
    etiquetaTomadoPorTi,
    tienePresupuestoReal,
  } from '$lib/util/estadosTrabajo';
  import { MAX_TITULO_TRABAJO } from '$lib/util/tituloSolicitud';
  import { tituloCorto } from '$lib/util/tituloCorto';
  import { lanzarTrabajoFiber, seguirLanzamientoFiber } from '$lib/servicios/fiberLanzamiento';
  import { repositorioSupabase } from '$lib/servicios/supabaseRepositorio';
  import type { LanzamientoDb } from '../../../movil/datos/tipos';
  import CajaInstruccion from './CajaInstruccion.svelte';
  import SelectorPlantilla from './SelectorPlantilla.svelte';
  import { datosDeTrabajo, datosParaManifiesto, type DatosPlanos } from '$lib/servicios/plantillas';
  import { onMount } from 'svelte';
  import TrazaAgente from '$lib/modulos/lienzo/TrazaAgente.svelte';
  import { crearTraza } from '$lib/modulos/lienzo/trazaModelo';
  import TrabajoPersistente from '$lib/modulos/persistente/TrabajoPersistente.svelte';
  import PantallaAjuste from '$lib/modulos/ajustes/PantallaAjuste.svelte';
  import LineaAjuste from '$lib/modulos/ajustes/LineaAjuste.svelte';
  import FiguraCamino from '$lib/modulos/ajustes/dibujo/FiguraCamino.svelte';
  import type { TonoLado } from '$lib/modulos/hoy/portadaHoyModelo';
  let { alVolver }: { alVolver: () => void } = $props();

  onMount(() => { iniciarSeguimiento(); void cargarCorridas(); return detenerSeguimiento; });
  const activa = $derived(fiber.activa?.project_id === trabajoSeleccionado()?.id ? fiber.activa : null);
  const guardada = $derived(fiber.corridas.find((c) => c.project_id === trabajoSeleccionado()?.id));
  const origenTraza = $derived(activa?.progreso ?? (!activa && guardada ? { receipts: guardada.receipts } : null));
  const traza = $derived(origenTraza ? crearTraza(origenTraza) : null);
  const corridaTraza = $derived(activa?.run_id ?? guardada?.run_id ?? '');

  const trabajo = $derived(trabajoSeleccionado());
  const enLinea = $derived(estaEnLinea());
  const esFdeAsignado = $derived(
    Boolean(trabajo?.fdeId && trabajos.perfil?.id && trabajo.fdeId === trabajos.perfil.id)
  );
  let aceptando = $state(false);
  let aviso = $state<string | null>(null);
  let editandoTitulo = $state(false);
  let nuevoTitulo = $state('');
  let guardandoTitulo = $state(false);
  let errorTitulo = $state<string | null>(null);
  let ultimoLanzamiento = $state<LanzamientoDb | null>(null);
  let abriendoLanzar = $state(false);
  let objetivoLanzar = $state('');
  let lanzando = $state(false);
  let errorLanzar = $state<string | null>(null);
  let plantillaElegida = $state<string | null>(null);
  let datosExtra = $state<DatosPlanos>({});
  let plantillaLista = $state(true);
  let viendoPersistente = $state(false);

  $effect(() => {
    const id = trabajo?.id;
    if (!id || !repositorioSupabase.configurado) {
      ultimoLanzamiento = null;
      return;
    }
    void repositorioSupabase
      .obtenerUltimoLanzamiento(id)
      .then((res) => {
        if (trabajo?.id === id) {
          ultimoLanzamiento = res;
          if (res?.estado === 'en_curso' && res.run_id) {
            seguirLanzamientoFiber(res, (actualizado) => {
              if (trabajo?.id === id) ultimoLanzamiento = actualizado;
            });
          }
        }
      })
      .catch(() => {
        if (trabajo?.id === id) ultimoLanzamiento = null;
      });
  });

  function abrirLanzar() {
    if (!trabajo || !esFdeAsignado || !enLinea) return;
    objetivoLanzar = (trabajo.resumenCompleto || trabajo.resumenCorto || trabajo.titulo || '').slice(0, 1200);
    errorLanzar = null;
    abriendoLanzar = true;
  }

  async function enviarLanzamiento(e: SubmitEvent) {
    e.preventDefault();
    if (!trabajo || !trabajos.perfil?.id || lanzando || !enLinea) return;
    if (plantillaElegida && !plantillaLista) {
      errorLanzar = 'Completá los datos del proyecto que pide la plantilla.';
      return;
    }
    const limpio = objetivoLanzar.trim();
    if (limpio.length < 1 || limpio.length > 1200) {
      errorLanzar = 'El objetivo debe tener entre 1 y 1200 caracteres.';
      return;
    }
    lanzando = true;
    errorLanzar = null;
    try {
      const origen = trabajo.empresario.id === trabajo.fdeId ? 'proyecto_propio' : 'trabajo';
      const creado = await lanzarTrabajoFiber(
        trabajo.id,
        trabajos.perfil.id,
        limpio,
        origen,
        (actualizado) => { if (trabajo?.id === actualizado.trabajo_id) ultimoLanzamiento = actualizado; },
        plantillaElegida
          ? { nombre: plantillaElegida, datos: datosParaManifiesto(datosDeTrabajo(trabajo), datosExtra) }
          : undefined
      );
      ultimoLanzamiento = creado;
      actualizarSeguimiento();
      abriendoLanzar = false;
    } catch (err) {
      errorLanzar = err instanceof Error ? err.message : String(err);
    } finally {
      lanzando = false;
    }
  }

  function iniciarRenombrar() {
    if (!trabajo || !esFdeAsignado || !enLinea) return;
    nuevoTitulo = trabajo.titulo;
    errorTitulo = null;
    editandoTitulo = true;
  }

  function cancelarRenombrar() {
    editandoTitulo = false;
    errorTitulo = null;
  }

  async function guardarTitulo(e: SubmitEvent) {
    e.preventDefault();
    if (!trabajo || guardandoTitulo || !enLinea) return;
    guardandoTitulo = true;
    errorTitulo = null;
    const res = await renombrarTrabajoActual(trabajo.id, nuevoTitulo);
    guardandoTitulo = false;
    if (res.ok) {
      editandoTitulo = false;
    } else {
      errorTitulo = res.error;
    }
  }

  async function aceptar() {
    if (!trabajo || trabajo.estado === 'en_curso' || aceptando || !enLinea) return;
    aceptando = true;
    aviso = null;
    const res = await aceptarTrabajoActual(trabajo.id);
    aceptando = false;
    if (res) {
      const titulo = tituloCorto(res.titulo) || res.titulo;
      const estado = etiquetaEstadoTrabajo(res.estadoDb ?? res.estado).toLocaleLowerCase('es');
      aviso = `Listo. «${titulo}» quedó tomado por vos (${estado}).`;
    }
  }

  function etiquetaQuien(quien: 'fde' | 'emp' | 'sistema', autor?: string): string {
    if (autor) return autor;
    if (quien === 'fde') return 'Consultor FDE';
    if (quien === 'emp') return 'Empresario';
    return 'Sistema';
  }

  const visual = $derived(trabajo ? estadoVisualTrabajo(trabajo) : 'inactivo');
  const pide = $derived(visual === 'necesita' || visual === 'error');
  const etiqueta = $derived(trabajo ? etiquetaEstadoTrabajo(trabajo.estadoDb ?? trabajo.estado) : '');
  // Un lado por hito. La figura necesita seis para reconocerse.
  const lados = $derived.by((): TonoLado[] => {
    const hitos = (trabajo?.hitos ?? []).slice(0, 12).map(h => h.estado === 'aprobado' ? 'lista' as const : h.estado === 'en_revision' ? 'curso' as const : 'pendiente' as const);
    return [...hitos, ...Array<TonoLado>(Math.max(0, 6 - hitos.length)).fill('pendiente')];
  });
  const aprobados = $derived(trabajo?.hitos.filter(h => h.estado === 'aprobado').length ?? 0);
  const enfocar = (nodo: HTMLElement) => { nodo.focus(); };
</script>

{#if viendoPersistente}
  <TrabajoPersistente trabajoId={trabajo?.id} trabajoTitulo={trabajo?.titulo} alCerrar={() => (viendoPersistente = false)} />
{:else if trabajo}
  {@const usadas = trabajo.reparacionesUsadas ?? 0}
  {#snippet dibujo(ancho: number)}
    <FiguraCamino {ancho} {lados} numero={trabajo.hitos.length ? `${aprobados}/${trabajo.hitos.length}` : ''} filas={[
      { titulo: etiqueta, dice: etiquetaEmpresario(trabajo.empresario.nombre, trabajo.empresario.negocio), tono: pide ? 'corte' : visual === 'curso' ? 'luz' : visual === 'terminado' ? 'firme' : 'quieto' },
      { titulo: `${usadas} de 3 reparaciones`, dice: usadas >= 3 ? 'Se agotaron: está en pausa' : trabajo.estado === 'pausado' ? 'En pausa' : 'Automáticas', tono: usadas >= 3 ? 'corte' : 'quieto' },
    ]} />
  {/snippet}
  <button type="button" class="aj-b suelto volver" onclick={alVolver}>‹ Volver a trabajos</button>
  <PantallaAjuste titulo={trabajo.titulo} detalle={trabajo.resumenCorto || undefined} {dibujo} encabezado="Trabajo" estado={trabajo.estado === 'en_curso' ? etiquetaTomadoPorTi(trabajo.estadoDb ?? trabajo.estado).replace('por ti', 'por vos') : etiqueta} mal={pide} ocupado={aceptando || lanzando}
    datos={[...(trabajo.hitos.length ? [['Hitos', `${aprobados} de ${trabajo.hitos.length}`] as const] : []), ...(tienePresupuestoReal(trabajo) ? [['Presupuesto', `$${trabajo.presupuestoMin.toLocaleString('es-CR')} a $${trabajo.presupuestoMax.toLocaleString('es-CR')}`] as const] : [])]}>
    {#snippet acciones()}
      {#if trabajo.estado !== 'en_curso'}<button type="button" class="aj-b grande lleno" disabled={aceptando || !enLinea} onclick={aceptar}>{aceptando ? 'Aceptando…' : 'Aceptar'}</button>{/if}
      {#if esFdeAsignado && enLinea && !abriendoLanzar}<button type="button" class="aj-b grande" class:lleno={trabajo.estado === 'en_curso'} onclick={abrirLanzar}>Lanzar</button>{/if}
    {/snippet}
    {#if aviso}<p class="aj-aviso" role="status">{aviso}</p>{/if}
    {#if trabajos.error}<p class="aj-aviso mal" role="alert">{trabajos.error}</p>{/if}
    {#if abriendoLanzar && esFdeAsignado && enLinea}
      <LineaAjuste titulo="Qué querés lograr" detalle="Hasta 1200 caracteres. Al confirmar, el agente empieza a trabajar y gasta cuota.">
        <form class="lanzar" onsubmit={enviarLanzamiento}>
          <textarea class="aj-campo" use:enfocar aria-label="Objetivo del lanzamiento" rows="4" maxlength={1200} bind:value={objetivoLanzar} disabled={lanzando}></textarea>
          <SelectorPlantilla {trabajo} bind:elegida={plantillaElegida} bind:extras={datosExtra} bind:listo={plantillaLista} />
          {#if errorLanzar}<p class="aj-aviso mal" role="alert">{errorLanzar}</p>{/if}
          <div><button type="submit" class="aj-b lleno" disabled={lanzando || !enLinea || (!!plantillaElegida && !plantillaLista)}>{lanzando ? 'Lanzando…' : 'Confirmar lanzamiento'}</button>
          <button type="button" class="aj-b suelto" onclick={() => (abriendoLanzar = false)} disabled={lanzando}>Cancelar</button></div>
        </form>
      </LineaAjuste>
    {/if}
    {#if ultimoLanzamiento && ultimoLanzamiento.trabajo_id === trabajo.id}
      <LineaAjuste titulo="Último lanzamiento" detalle={[`${etiquetaEstadoLanzamiento(ultimoLanzamiento.estado)}.`, ultimoLanzamiento.error].filter(Boolean).join(' ')} mal={!!ultimoLanzamiento.error} />
    {/if}
    {#if traza?.spans.length}
      <TrazaAgente spans={traza.spans} duracion={traza.duracion} enVivo={activa?.status === 'RUNNING'} corridaId={corridaTraza} rotulo="Progreso de Fiber" />
    {:else if !activa && guardada && guardada.receipts.length}
      <LineaAjuste titulo="Progreso de Fiber" detalle="Esta corrida no guardó tiempos." />
    {/if}
    {#if esFdeAsignado}
      <LineaAjuste titulo="Nombre del trabajo" detalle={editandoTitulo ? undefined : trabajo.titulo}>
        {#snippet control(id, ayuda)}{#if !editandoTitulo}<button {id} aria-describedby={ayuda} type="button" class="aj-b" disabled={!enLinea} onclick={iniciarRenombrar}>Renombrar</button>{/if}{/snippet}
        {#if editandoTitulo}
          <form class="aj-forma" onsubmit={guardarTitulo}>
            <input class="aj-campo" use:enfocar aria-label="Nuevo nombre del trabajo" maxlength={MAX_TITULO_TRABAJO} bind:value={nuevoTitulo} disabled={guardandoTitulo} onkeydown={e => { if (e.key === 'Escape') { e.stopPropagation(); cancelarRenombrar(); } }} />
            <button type="submit" class="aj-b lleno" disabled={guardandoTitulo || !enLinea}>{guardandoTitulo ? 'Guardando…' : 'Guardar'}</button>
            <button type="button" class="aj-b suelto" onclick={cancelarRenombrar} disabled={guardandoTitulo}>Cancelar</button>
          </form>
          {#if errorTitulo}<p class="aj-aviso mal" role="alert">{errorTitulo}</p>{/if}
        {/if}
      </LineaAjuste>
    {/if}
    <LineaAjuste titulo="Trabajo persistente" detalle="Sus objetivos y fases en Quimera.">
      {#snippet control(id, ayuda)}<button {id} aria-describedby={ayuda} type="button" class="aj-b" onclick={() => (viendoPersistente = true)}>Abrir</button>{/snippet}
    </LineaAjuste>
    <section class="bloque" aria-label="Línea de tiempo del trabajo">
      <h2>Línea de tiempo</h2>
      {#if !trabajo.mensajes.length}<p class="aj-aviso">Todavía no hay movimientos. Escribí o dictá una instrucción para empezar.</p>
      {:else}
        <ol>
          {#each trabajo.mensajes as m (m.id)}
            <li class={m.quien}><strong>{etiquetaQuien(m.quien, m.autor)}{#if m.hora}<small>{m.hora}</small>{/if}</strong><p>{m.texto}</p>
              {#if m.adjunto}<p class="adjunto"><Icono nombre="adjunto" /><b>{m.adjunto.nombre}</b> {m.adjunto.detalle}</p>{/if}</li>
          {/each}
        </ol>
      {/if}
      <CajaInstruccion trabajoId={trabajo.id} />
    </section>
    <details class="bloque" use:plegable>
      <summary>Hitos, aclaraciones y empresario</summary>
      <dl>
        <dt>Hitos</dt>{#each trabajo.hitos as h (h.id)}<dd>{h.numero} · {h.titulo} (${h.monto.toLocaleString('es-CR')})</dd>{:else}<dd>Ninguno.</dd>{/each}
        <dt>Por aclarar</dt>{#each trabajo.contradicciones as c (c)}<dd>{c}</dd>{:else}<dd>Nada.</dd>{/each}
        <dt>Empresario</dt><dd>{etiquetaEmpresario(trabajo.empresario.nombre, trabajo.empresario.negocio)} · {trabajo.empresario.trabajos} {trabajo.empresario.trabajos === 1 ? 'trabajo' : 'trabajos'} · {trabajo.empresario.calificacion > 0 ? `${trabajo.empresario.calificacion} de 5` : 'Sin calificaciones todavía'}</dd>
      </dl>
    </details>
  </PantallaAjuste>
{/if}

<style>
  .volver { margin:0 0 8px -16px; }
  .lanzar { display:grid; gap:12px; padding:10px 0 6px; } .lanzar textarea { width:100%; resize:vertical; line-height:1.45; } .lanzar > div { display:flex; flex-wrap:wrap; gap:8px; }
  .bloque { padding:18px 0; border-top:1px solid var(--aj-raya); }
  h2 { margin:0 0 10px; font:600 22px/1.2 var(--titulo); color:var(--hoy-titulo); }
  ol { display:grid; gap:0; margin:0; padding:0; list-style:none; }
  li { position:relative; padding:0 0 18px 30px; }
  li::before { content:''; position:absolute; left:3px; top:6px; width:9px; height:9px; border:3px solid var(--figura-lista); transform:rotate(45deg); }
  li.sistema::before { border-color:var(--aj-camino); }
  li:not(:last-child)::after { content:''; position:absolute; left:8.5px; top:26px; bottom:-1px; width:4px; background:var(--aj-camino); }
  li strong { font-size:15px; font-weight:600; } small { margin-inline-start:10px; font-size:14px; font-weight:400; color:var(--txt2); }
  li p { margin:2px 0 0; max-width:70ch; font-size:15px; line-height:1.45; color:var(--txt2); overflow-wrap:anywhere; user-select:text; }
  .adjunto { display:flex; align-items:center; gap:8px; } .adjunto :global(.ic) { width:16px; height:16px; }
  summary { font-size:16px; font-weight:600; cursor:default; } summary:hover { color:var(--hoy-titulo); } summary:focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:3px; }
  dl { margin:0; } dt { margin-top:12px; font-size:15px; font-weight:600; } dd { margin:3px 0 0; font-size:14px; color:var(--txt2); }
</style>
