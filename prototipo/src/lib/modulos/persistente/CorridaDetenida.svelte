<script lang="ts">
  import { onMount } from 'svelte';
  import type { ObjetivoPersistente, TareaObjetivo } from '$lib/servicios/objetivos';
  import { sondear } from '$lib/util/sondeo';
  import { cargarTareas } from '$lib/estado';
  import { avisoDetencion, corridaDetenida } from './corridaDetenida';
  import { escucharDespertar, servicioCorridaDetenida } from './corridaDetenidaServicio';

  let { objetivo }: { objetivo: ObjetivoPersistente } = $props();
  let ocupado = $state(false), error = $state('');
  let pendientes = $state<Record<string, { mision: string; desde: number; cursor: number }>>({});
  const detenidas = $derived(objetivo.cancelado ? [] : objetivo.tareas.filter(corridaDetenida));
  const despiertas = $derived(objetivo.cancelado ? [] : objetivo.tareas.filter(t => pendientes[t.id] && t.mision === pendientes[t.id].mision && t.estado === 'en_curso'));

  $effect(() => {
    if (!despiertas.length) return;
    return sondear(async () => {
      for (const tarea of despiertas) {
        const marca = pendientes[tarea.id];
        if (!marca) continue;
        try {
          const salida = await servicioCorridaDetenida.comprobarSalida(marca.mision, marca.desde, marca.cursor);
          if (pendientes[tarea.id] === marca) {
            if (salida.respondio) {
              const nuevas = { ...pendientes }; delete nuevas[tarea.id]; pendientes = nuevas;
            } else { marca.cursor = salida.desde; }
          }
        } catch (e) { error = `No se pudo comprobar la salida del agente: ${String(e)}`; }
      }
    }, 5000);
  });

  onMount(() => {
    let desmontado = false, quitar = () => {};
    void escucharDespertar(() => {
      const desde = Date.now();
      pendientes = Object.fromEntries(objetivo.tareas.filter(t => t.estado === 'en_curso' && t.mision)
        .map(t => [t.id, { mision: t.mision!, desde, cursor: 0 }]));
      void cargarTareas(true);
    }).then(fn => { if (desmontado) fn(); else quitar = fn; })
      .catch(e => { if (!desmontado) error = `No se pudo escuchar el aviso de despertar: ${String(e)}`; });
    return () => { desmontado = true; quitar(); };
  });

  async function ejecutar(accion: 'reanudar' | 'cancelar', tarea: TareaObjetivo) {
    if (ocupado) return;
    ocupado = true; error = '';
    try { await servicioCorridaDetenida.actuarDespierta(accion, objetivo.id, tarea); await cargarTareas(true); }
    catch (e) { error = e instanceof Error ? e.message : String(e); }
    finally { ocupado = false; }
  }
</script>

{#each detenidas as tarea (tarea.id)}
  <section class="detenida" aria-label="Corrida detenida">
    <p role="status"><strong>{avisoDetencion(tarea)}</strong></p>
    <p>{tarea.criterio}. Se conservó el checkpoint. Reanudar inicia un nuevo intento y puede consumir cuota.</p>
    <div class="acciones">
      <button class="b primario" disabled={ocupado} onclick={() => void ejecutar('reanudar', tarea)}>Reanudar</button>
      <button class="b" disabled={ocupado} onclick={() => void ejecutar('cancelar', tarea)}>Cancelar</button>
    </div>
  </section>
{/each}
{#each despiertas as tarea (tarea.id)}
  <section class="detenida" aria-label="Aviso al despertar">
    <p role="status"><strong>Esta corrida puede estar detenida tras la suspensión.</strong></p>
    <p>{tarea.criterio}. Puede recuperarse sola. Reanudar detiene este intento y continúa desde su checkpoint; puede consumir cuota.</p>
    <div class="acciones">
      <button class="b primario" disabled={ocupado} onclick={() => void ejecutar('reanudar', tarea)}>Reanudar</button>
      <button class="b" disabled={ocupado} onclick={() => void ejecutar('cancelar', tarea)}>Cancelar</button>
    </div>
  </section>
{/each}
{#if error}<p role="alert">{error}</p>{/if}

<style>
  .detenida{padding:12px 16px;margin:8px 16px;border:1px solid var(--linea2);border-radius:var(--r-panel);background:var(--atnf);color:var(--txt);font-size:var(--f-base)}
  p{margin:0 0 8px;overflow-wrap:anywhere}.acciones{display:flex;flex-wrap:wrap;gap:8px}
</style>
