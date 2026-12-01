<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  // Avance real del objetivo del proyecto leído desde servicioObjetivos.listar() cada 5 s (sin bloquear).
  import { tareasUI, cargarTareas } from '$lib/estado/tareas.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import {
    etiquetaEstadoObjetivo,
    etiquetaEstadoTarea,
  } from '$lib/servicios/objetivos';

  let {
    trabajoId,
    objetivoActivoId = null,
    refrescarClave = 0,
  }: {
    trabajoId?: string;
    objetivoActivoId?: string | null;
    refrescarClave?: number;
  } = $props();

  const objetivos = $derived(tareasUI.objetivos);
  let cargando = $state(false);
  let error = $state<string | null>(null);
  let abierto = $state(false);

  const objetivoActual = $derived.by(() => {
    if (!objetivoActivoId) return null;
    return objetivos.find((o) => o.id === objetivoActivoId) ?? null;
  });

  const faseActual = $derived.by(() => {
    if (!objetivoActual) return null;
    return (
      objetivoActual.tareas.find((t) => t.estado === 'en_curso') ??
      objetivoActual.tareas.find((t) => t.estado === 'esperando_aprobacion') ??
      objetivoActual.tareas.find((t) => t.estado === 'pendiente') ??
      objetivoActual.tareas[objetivoActual.tareas.length - 1] ??
      null
    );
  });

  async function cargar(silencioso: boolean) {
    if (!objetivoActivoId) {
      error = null;
      return;
    }
    if (!silencioso) {
      cargando = true;
    }
    try {
      await cargarTareas(true);
      if (tareasUI.error) throw new Error(tareasUI.error);
      error = null;
    } catch (err) {
      error = err instanceof Error ? err.message : String(err);
    } finally {
      if (!silencioso) cargando = false;
    }
  }



  $effect(() => {
    void refrescarClave;
    if (refrescarClave > 0) void cargar(true);
  });

  function tonoDeEstado(estado: string): 'ok' | 'vivo' | 'alerta' | 'neutro' {
    if (estado === 'verificado' || estado === 'verificada') return 'ok';
    if (estado === 'en_curso' || estado === 'esperando_operador' || estado === 'esperando_aprobacion') return 'vivo';
    if (estado === 'bloqueado' || estado === 'bloqueada' || estado === 'fallida' || estado === 'cancelado') return 'alerta';
    return 'neutro';
  }
</script>

<section class="avance blq" aria-label="Avance real del objetivo">
  <button type="button" class="resumen-toggle" aria-expanded={abierto} onclick={() => abierto = !abierto}>Avance del objetivo{objetivoActual ? ` · ${etiquetaEstadoObjetivo(objetivoActual.estado)}` : ''}</button>
  {#if abierto}
  <div transition:suave={{ soloOpacidad:true }}>
  <header class="blq-cab avance-cab">
    <div>
      <h2>Avance del objetivo</h2>
      <span class="mono sub-avance">Actualización automática cada 5 s</span>
    </div>
    <button
      type="button"
      class="btn-ic"
      aria-label="Actualizar avance"
      onclick={() => void cargar(false)}
    >
      <Icono nombre="girando" clase={cargando ? 'gira' : ''} />
    </button>
  </header>

  {#if error}
    <p transition:suave|global class="estado-nota" role="alert">
      No se pudo leer el estado de objetivos: {error}
    </p>
  {:else if !objetivoActual}
    <p class="estado-nota">
      {objetivoActivoId
        ? 'El objetivo vinculado no aparece en el orquestador. Actualiza o revisa la lista de objetivos del trabajo.'
        : trabajoId
          ? 'Aún no se ha enviado un plan al orquestador desde este chat.'
          : 'Vincula un trabajo para consultar el avance de su objetivo.'}
    </p>
  {:else}
    <div class="resumen-obj">
      <div class="resumen-titulo">
        <strong>{objetivoActual.titulo}</strong>
        <span class="pildora tono-{tonoDeEstado(objetivoActual.estado)} mono">{etiquetaEstadoObjetivo(objetivoActual.estado)}</span>
      </div>
      {#if faseActual}
        <p class="fase-actual">
          Fase actual: <strong class="mono">{faseActual.id}</strong> — {etiquetaEstadoTarea(faseActual.estado)}
        </p>
      {/if}
    </div>

    <ol class="fases-estado">
      {#each objetivoActual.tareas as tarea, idx (tarea.id)}
        <li class="fase-item">
          <span class="idx mono">{idx + 1}</span>
          <div class="fase-info">
            <span class="fase-nombre mono">{tarea.id}</span>
            <small>{tarea.criterio}</small>
          </div>
          <span class="pildora tono-{tonoDeEstado(tarea.estado)} mono">{etiquetaEstadoTarea(tarea.estado)}</span>
        </li>
      {/each}
    </ol>
  {/if}
  </div>
  {/if}
</section>

<style>
  .avance {
    margin-top: 12px;
    padding: 14px 16px;
  }
  .resumen-toggle { width: 100%; text-align: left; color: var(--txt2); font-size: 0.75rem; }
  .avance-cab {
    margin-bottom: 10px;
  }
  .sub-avance {
    color: var(--txt3);
  }
  .estado-nota {
    margin: 0;
    color: var(--txt2);
    font-size: 0.8125rem;
  }
  .resumen-obj {
    display: flex;
    flex-direction: column;
    gap: 4px;
    margin-bottom: 10px;
  }
  .resumen-titulo {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    flex-wrap: wrap;
  }
  .fase-actual {
    margin: 0;
    font-size: 0.78125rem;
    color: var(--txt2);
  }
  .fases-estado {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
    gap: 8px;
  }
  .fase-item {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 10px;
    border-radius: 10px;
    background: var(--panel);
    box-shadow: inset 0 0 0 1px var(--linea);
    min-width: 0;
  }
  .idx {
    width: 20px;
    height: 20px;
    border-radius: 6px;
    background: var(--panel);
    display: grid;
    place-items: center;
    color: var(--txt3);
    flex: none;
  }
  .fase-info {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
  .fase-nombre {
    color: var(--txt);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .fase-info small {
    color: var(--txt3);
    font-size: 0.71875rem;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .pildora {
    padding: 2px 7px;
    border-radius: 999px;
    background: var(--panel);
    color: var(--txt2);
    flex: none;
  }
  .pildora.tono-ok {
    background: color-mix(in srgb, var(--ok) 16%, transparent);
    color: var(--pri-t);
  }
  .pildora.tono-vivo {
    background: var(--atnf);
    color: var(--atn);
  }
  .pildora.tono-alerta {
    background: color-mix(in srgb, var(--rojo) 16%, transparent);
    color: var(--rojo);
  }
</style>
