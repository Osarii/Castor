<script lang="ts">
  // Barra de Proyectos agrupada por dispositivo de la cuenta (Esta Mac, PC Windows…).
  // Cada proyecto muestra debajo sus tareas en vivo.
  import {
    nav,
    proyectos,
    dispositivos,
    reuniones,
    irProyecto,
    alternarPlegado,
    obtenerErrorServidorBarra,
    reintentarCargaServidor,
  } from '$lib/estado';
  import type { EstadoTarea } from '$lib/tipos';
  import type { NombreIcono } from '$lib/iconos';
  import Icono from '$lib/ui/Icono.svelte';
  import Nav from '$lib/ui/Nav.svelte';
  import { agruparPorDispositivo } from './agrupar';

  let { onCrearProyecto }: { onCrearProyecto?: () => void } = $props();

  const errorActivo = $derived(obtenerErrorServidorBarra());
  const filas = $derived(agruparPorDispositivo(dispositivos.lista, proyectos.lista, dispositivos.plegados));
  const activo = $derived(nav.proyecto);
  const iconoTarea: Record<EstadoTarea, NombreIcono> = { corriendo: 'girando', hecha: 'hecho', pendiente: 'reloj', error: 'alerta' };

  function textoDetalleError(tipo: string | undefined): string {
    switch (tipo) {
      case 'sin_conexion':
        return 'El servidor local en 127.0.0.1:8080 no responde. Comprueba que el servicio de Quimera esté activo.';
      case 'sin_token':
        return 'Esperando la inicialización del servidor embebido.';
      case 'no_autorizado':
        return 'El servidor de Quimera no autorizó la conexión. Se intentará renovar el acceso.';
      case 'servidor':
        return errorActivo?.mensaje || 'El servidor devolvió un error inesperado.';
      default:
        return 'No fue posible comunicar con el servidor de Quimera.';
    }
  }
</script>

{#if errorActivo}
  <div class="aviso-servidor" role="alert">
    <div class="aviso-cab">
      <Icono nombre="alerta" />
      <span class="tit-aviso">No se pudo conectar con el servidor de Quimera</span>
    </div>
    <p class="det-aviso">{textoDetalleError(errorActivo.tipo)}</p>
    <button
      type="button"
      class="btn-reintentar"
      onclick={() => void reintentarCargaServidor()}
      disabled={proyectos.cargando || reuniones.cargando}
    >
      <Icono nombre="girando" clase={proyectos.cargando || reuniones.cargando ? 'girar-anim' : ''} />
      <span>{proyectos.cargando || reuniones.cargando ? 'Reintentando…' : 'Reintentar'}</span>
    </button>
  </div>
{:else if proyectos.cargado && proyectos.lista.length === 0 && filas.length === 0}
  <div class="proyectos-vacio">
    <p class="vacio-txt">No hay proyectos todavía.</p>
    {#if onCrearProyecto}
      <button type="button" class="btn-crear-primer" onclick={onCrearProyecto}>
        <Icono nombre="mas" />
        <span>Crear proyecto</span>
      </button>
    {/if}
  </div>
{:else}
  <Nav items={filas} {activo} esCabecera={(f) => f.tipo === 'disp'} onelegir={(f) => irProyecto(f.id)}>
    {#snippet item(f)}
      {#if f.tipo === 'disp'}
        <button class="disp" aria-expanded={!f.plegado} onclick={() => alternarPlegado(f.d.id)}
          title={f.d.enLinea ? 'En línea' : 'Desconectado'}>
          <Icono nombre={f.d.sistema === 'mac' ? 'portatil' : f.d.sistema === 'movil' ? 'celular' : 'monitor'} />
          <span class="dn">{f.d.nombre}<small>{f.d.detalle}</small></span>
          <i class="punto" class:en-linea={f.d.enLinea} aria-label={f.d.enLinea ? 'en línea' : 'desconectado'}></i>
          <span class="cuenta">{f.cuenta}</span>
          <Icono nombre="sig" clase="plegar" />
        </button>
      {:else}
        <span class="proy">
          <span class="fila1">
            <span class="mini" style:background={f.p.color}>{f.p.iniciales}</span>
            <span class="t">{f.p.nombre}<small>{f.p.subtitulo}</small></span>
            <span class="estado-punto" class:corriendo={f.p.tareas.some((t) => t.estado === 'corriendo')} class:error={f.p.tareas.some((t) => t.estado === 'error')} class:hecha={f.p.estado === 'ok'} aria-label={f.p.estadoTexto} title={f.p.estadoTexto}></span>
          </span>
          {#if f.p.tareas.length}
            <span class="tareas">
              {#each f.p.tareas.slice(0, 2) as t (t.id)}
                <span class="tarea {t.estado}"><Icono nombre={iconoTarea[t.estado]} /><span class="tt">{t.texto}</span><span class="cu">{t.cuando}</span></span>
              {/each}
            </span>
          {/if}
        </span>
      {/if}
    {/snippet}
  </Nav>
  {#if proyectos.cargado && proyectos.lista.length === 0 && filas.length > 0}
    <div class="proyectos-vacio-disp">
      <p class="vacio-txt">Sin proyectos en este equipo.</p>
      {#if onCrearProyecto}
        <button type="button" class="btn-crear-primer" onclick={onCrearProyecto}>
          <Icono nombre="mas" />
          <span>Crear proyecto</span>
        </button>
      {/if}
    </div>
  {/if}
{/if}

<style>
  /* Aviso honesto de error de servidor */
  .aviso-servidor {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px 12px;
    border-radius: 12px;
    background: var(--panel);
    border: 1px solid rgba(217, 119, 111, 0.4);
    color: var(--txt);
    margin: 4px 2px;
  }
  .aviso-cab {
    display: flex;
    align-items: flex-start;
    gap: 7px;
  }
  .aviso-cab :global(.ic) {
    width: 15px;
    height: 15px;
    color: #d9776f;
    flex: none;
    margin-top: 1px;
  }
  .tit-aviso {
    font-size: 0.75rem;
    font-weight: 600;
    line-height: 1.3;
    color: var(--txt);
  }
  .det-aviso {
    margin: 0;
    font-size: 0.6875rem;
    line-height: 1.35;
    color: var(--txt3);
  }
  .btn-reintentar {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    padding: 6px 10px;
    border-radius: 8px;
    background: var(--linea2);
    color: var(--txt);
    font-size: 0.71875rem;
    font-weight: 600;
    cursor: pointer;
    transition: background-color 0.2s, opacity 0.2s;
    align-self: flex-start;
  }
  .btn-reintentar:hover:not(:disabled) {
    background: var(--hover);
  }
  .btn-reintentar:disabled {
    opacity: 0.6;
    cursor: not-allowed;
  }
  .btn-reintentar :global(.ic) {
    width: 13px;
    height: 13px;
  }
  :global(.girar-anim) {
    animation: girar 0.9s linear infinite;
  }

  /* Estado vacío de verdad */
  .proyectos-vacio,
  .proyectos-vacio-disp {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 8px;
    padding: 8px 10px;
    border-radius: 11px;
    background: var(--panel);
    box-shadow: inset 0 0 0 1px var(--linea);
    margin: 4px 2px;
  }
  .vacio-txt {
    margin: 0;
    font-size: 0.75rem;
    color: var(--txt3);
  }
  .btn-crear-primer {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 5px 9px;
    border-radius: 8px;
    background: var(--pri);
    color: var(--sobre-pri);
    font-size: 0.71875rem;
    font-weight: 600;
    cursor: pointer;
    transition: opacity 0.2s;
  }
  .btn-crear-primer:hover {
    opacity: 0.9;
  }
  .btn-crear-primer :global(.ic) {
    width: 13px;
    height: 13px;
  }

  /* Cabecera de dispositivo */
  .disp {
    display: flex; align-items: center; gap: 9px; width: 100%; padding: 7px 9px; border-radius: 11px; text-align: left;
    background: var(--panel); box-shadow: inset 0 0 0 1px var(--linea); color: var(--txt); transition: background-color 0.2s;
  }
  .disp:hover { background: var(--linea2); }
  .disp :global(.ic) { width: 16px; height: 16px; color: var(--txt2); }
  .dn { flex: 1; min-width: 0; font-weight: 600; font-size: 0.8125rem; line-height: 1.2; }
  .dn small { display: block; font-weight: 400; font-size: 0.71875rem; color: var(--txt3); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .punto { width: 7px; height: 7px; border-radius: 50%; background: var(--txt3); flex: none; }
  .punto.en-linea { background: var(--ok); box-shadow: 0 0 0 3px color-mix(in srgb, var(--ok) 25%, transparent); }
  .cuenta { font: 500 0.6875rem var(--mono); color: var(--txt2); background: var(--panel); border-radius: 6px; padding: 1px 6px; }
  .disp :global(.plegar) { width: 14px; height: 14px; transform: rotate(90deg); transition: transform var(--t-medio) var(--e-out); }
  .disp[aria-expanded='false'] :global(.plegar) { transform: none; }

  /* Proyecto con sus tareas */
  .proy { display: flex; flex-direction: column; gap: 5px; width: 100%; min-width: 0; padding-left: 4px; }
  .fila1 { display: flex; align-items: center; gap: 10px; min-width: 0; }
  .mini { width: 28px; height: 28px; border-radius: 8px; display: grid; place-items: center; font: 700 0.75rem var(--sans); color: #fff; flex: none; }
  .t { display: flex; flex-direction: column; line-height: 1.25; min-width: 0; flex: 1; }
  .t small { color: var(--txt3); font-size: 0.75rem; }
  .n.nuevo { font: 500 0.65625rem var(--mono); color: var(--sobre-pri); background: var(--pri); border-radius: 6px; padding: 1px 6px; letter-spacing: 0.04em; }
  .estado-punto{width:8px;height:8px;border-radius:50%;background:var(--atn);flex:none}.estado-punto.corriendo{background:var(--ok)}.estado-punto.error{background:var(--rojo)}.estado-punto.hecha{background:var(--ok)}
  .tareas { display: flex; flex-direction: column; gap: 3px; padding-left: 38px; }
  .tarea { display: flex; align-items: center; gap: 6px; font-size: 0.75rem; color: var(--txt2); min-width: 0; }
  .tarea :global(.ic) { width: 13px; height: 13px; flex: none; }
  .tt { flex: 1; min-width: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .cu { font: 500 0.6875rem var(--mono); color: var(--txt3); flex: none; }
  .tareas .tarea.corriendo :global(.ic) { color: var(--ok); animation: girar 0.9s linear infinite; }
  .tareas .tarea.hecha :global(.ic) { color: var(--ok); }
  .tareas .tarea.pendiente :global(.ic) { color: var(--pri-t); }
  .tareas .tarea.error :global(.ic) { color: var(--rojo); }
  @keyframes girar { to { transform: rotate(360deg); } }
</style>
