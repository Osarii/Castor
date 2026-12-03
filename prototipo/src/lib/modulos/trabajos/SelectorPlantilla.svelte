<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  // Elige una plantilla de Fiber y muestra qué huecos se rellenan con qué dato del proyecto y cuáles faltan.
  // Lo que falta se pide aquí; nada se inventa. Lo que escribe el FDE se guarda en este equipo por trabajo.
  import { onMount } from 'svelte';
  import {
    cargarExtras, creativos, datosDeTrabajo, estadoDeHuecos, faltantes, guardarExtras, listarPlantillas,
    type DatosPlanos, type EstadoHueco, type Plantilla,
  } from '$lib/servicios/plantillas';
  import type { Trabajo } from '$lib/tipos';

  let { trabajo, elegida = $bindable(null), extras = $bindable({}), listo = $bindable(true) }: {
    trabajo: Trabajo;
    elegida: string | null;
    extras: DatosPlanos;
    /** false mientras falte algún dato obligatorio de la plantilla elegida. */
    listo: boolean;
  } = $props();

  let plantillas = $state<Plantilla[]>([]);
  let cargando = $state(true);
  let error = $state<string | null>(null);

  onMount(async () => {
    extras = cargarExtras(trabajo.id);
    try {
      const lista = await listarPlantillas();
      plantillas = lista.plantillas;
      if (lista.errores.length) error = `No se pudo leer: ${lista.errores.map((e) => e.nombre).join(', ')}.`;
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      cargando = false;
    }
  });

  const plantilla = $derived(plantillas.find((p) => p.nombre === elegida) ?? null);
  const base = $derived(datosDeTrabajo(trabajo));
  const estados = $derived<EstadoHueco[]>(plantilla ? estadoDeHuecos(plantilla, base, extras) : []);
  const faltan = $derived(faltantes(estados));
  const aRedactar = $derived(creativos(estados));
  $effect(() => { listo = !plantilla || faltan.length === 0; });

  function escribir(ruta: string, valor: string) {
    extras = { ...extras, [ruta]: valor };
    guardarExtras(trabajo.id, extras);
  }
  const ETIQUETA = { listo: 'Listo', falta: 'Falta', opcional: 'Opcional', redactar: 'Lo escribe el agente' } as const;
</script>

<div class="plantilla">
  <label for="esc-plantilla" class="mono">Plantilla (opcional)</label>
  <select id="esc-plantilla" bind:value={elegida} disabled={cargando || !plantillas.length}>
    <option value={null}>{cargando ? 'Cargando…' : plantillas.length ? 'Sin plantilla: el agente escribe todo' : 'No hay plantillas disponibles'}</option>
    {#each plantillas as p (p.nombre)}
      <option value={p.nombre}>{p.nombre}</option>
    {/each}
  </select>
  {#if error}<p transition:suave|global class="plantilla-err" role="alert">{error}</p>{/if}

  {#if plantilla}
    {#if plantilla.descripcion}<p class="plantilla-desc">{plantilla.descripcion}</p>{/if}
    <ul class="huecos" aria-label="Huecos de la plantilla">
      {#each estados as e (e.hueco.nombre)}
        <li class="hueco {e.estado}">
          <div class="hueco-cab">
            <span class="hueco-nombre mono">{e.hueco.nombre}</span>
            <span class="hueco-estado">{ETIQUETA[e.estado]}</span>
          </div>
          <span class="hueco-desc">{e.hueco.descripcion}</span>
          {#if e.estado === 'redactar'}
            <span class="hueco-valor">Lo redacta el agente con los datos del proyecto.</span>
          {:else if e.fuente === 'trabajo'}
            <span class="hueco-valor">{e.valor} <small>· del proyecto</small></span>
          {:else}
            <input
              type="text"
              value={extras[e.hueco.dato ?? ''] ?? ''}
              placeholder={e.estado === 'falta' ? 'Requerido para esta plantilla' : 'Opcional'}
              aria-label={e.hueco.descripcion || e.hueco.nombre}
              aria-required={e.estado === 'falta'}
              oninput={(ev) => escribir(e.hueco.dato ?? '', ev.currentTarget.value)}
            />
          {/if}
        </li>
      {/each}
    </ul>
    <p class="plantilla-resumen mono" aria-live="polite">
      {#if faltan.length}
        Faltan {faltan.length} {faltan.length === 1 ? 'dato' : 'datos'} del proyecto: no se puede lanzar hasta completarlos.
      {:else if aRedactar.length}
        Todo se rellena con datos del proyecto salvo {aRedactar.length} {aRedactar.length === 1 ? 'hueco' : 'huecos'} creativos.
      {:else}
        Todo se rellena con datos del proyecto; no se invoca ningún modelo.
      {/if}
    </p>
  {/if}
</div>

<style>
  .plantilla { display: grid; gap: 8px; }
  .plantilla select, .hueco input {
    border: 1px solid var(--linea2);
    border-radius: var(--r-sm);
    background: var(--panel);
    color: var(--txt);
    padding: 8px 10px;
    font: inherit;
    font-size: 0.84375rem;
    min-height: 40px;
  }
  .plantilla-desc { margin: 0; font-size: 0.8125rem; color: var(--txt2); }
  .plantilla-err { margin: 0; font-size: 0.78125rem; color: var(--atn); }
  .huecos { list-style: none; margin: 0; padding: 0; display: grid; gap: 8px; }
  .hueco {
    display: grid;
    gap: 4px;
    padding: 10px 12px;
    border: 1px solid var(--linea);
    border-radius: var(--r-sm);
    background: var(--panel);
  }
  .hueco.listo { border-color: var(--pri-t); box-shadow: 0 0 0 1px var(--pri-t); }
  .hueco.falta { border-left-color: var(--atn); background: var(--atnf); }
  .hueco.opcional, .hueco.redactar { border-left-color: var(--linea2); }
  .hueco-cab { display: flex; justify-content: space-between; gap: 8px; align-items: baseline; }
  .hueco-nombre { font-size: 0.75rem; color: var(--txt); }
  .hueco-estado { font: 600 0.6875rem var(--mono); color: var(--txt3); }
  .hueco.falta .hueco-estado { color: var(--atn); }
  .hueco.listo .hueco-estado { color: var(--pri-t); }
  .hueco-desc { font-size: 0.78125rem; color: var(--txt2); }
  .hueco-valor { font-size: 0.84375rem; color: var(--txt); }
  .hueco-valor small { color: var(--txt3); }
  .plantilla-resumen { margin: 0; font-size: 0.75rem; color: var(--txt2); }
</style>
