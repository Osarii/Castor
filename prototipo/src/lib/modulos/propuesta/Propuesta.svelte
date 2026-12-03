<script lang="ts">
  import { plegable, suave } from '$lib/ui/transicion';
  import { usarNavegacion } from '$lib/estado/navegacion.svelte';
  import { propuesta, crearDesdePropuesta } from '$lib/estado';
  import Icono from '$lib/ui/Icono.svelte';

  const { irProyecto } = usarNavegacion();
  const p = $derived(propuesta.datos);
</script>

{#if p}
  <section class="tarjeta propuesta" aria-label="Propuesta de proyecto">
    <header>
      <Icono nombre={propuesta.fase === 'creada' ? 'check' : 'onda'} />
      <div class="titulo">
        <h2>{propuesta.fase === 'creada' ? 'Proyecto creado' : 'Llegó una entrevista nueva'}</h2>
        <p>{p.transcripcion} · {p.cuando}</p>
      </div>
      {#if propuesta.fase === 'creada'}
        <button type="button" class="b" onclick={() => irProyecto(p.proyecto.id, 'lienzo')}>
          Abrir en el lienzo <Icono nombre="sig" />
        </button>
      {:else}
        <button type="button" class="b primario" disabled={propuesta.fase === 'creando'} onclick={crearDesdePropuesta}>
          <Icono nombre="mas" />{propuesta.fase === 'creando' ? 'Creando…' : 'Crear proyecto'}
        </button>
      {/if}
    </header>
    {#if propuesta.error}
      <div transition:suave|global class="banda" role="alert"><Icono nombre="alerta" />{propuesta.error}</div>
    {/if}
    {#if propuesta.fase === 'creada' && propuesta.aviso}
      <p class="banda aviso" role="status">{propuesta.aviso}</p>
    {/if}
    <details use:plegable>
      <summary>Ver detalles de la propuesta</summary>
      <dl>
        {#each p.datos as d (d.paso)}
          <div>
            <dt>
              {d.dt}
              {#if propuesta.pasosHechos.includes(d.paso)}<Icono nombre="check" clase="ok" />{/if}
            </dt>
            <dd class:alerta={d.alerta}>{d.dd}{#if d.nota}<small>{d.nota}</small>{/if}</dd>
          </div>
        {/each}
      </dl>
      {#if propuesta.fase !== 'creada'}
        <p>La entrevista y los requisitos quedarán conectados en el lienzo.</p>
      {/if}
    </details>
  </section>
{/if}

<style>
  .propuesta { display: grid; gap: 8px; min-width: 0; padding: 12px 16px; overflow-wrap: anywhere; }
  header { display: flex; align-items: center; flex-wrap: wrap; gap: 12px; }
  header > :global(.ic) { flex: none; color: var(--pri-t); }
  .titulo { flex: 1 1 12rem; min-width: 0; }
  h2 { margin: 0; font-size: var(--f-base); }
  p { margin: 0; font-size: var(--f-sec); color: var(--txt2); }
  .banda { margin: 0; }
  summary { width: fit-content; cursor: pointer; color: var(--txt2); font-size: var(--f-sec); }
  dl { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 10rem), 1fr)); gap: 12px; margin: 8px 0; }
  dt { display: flex; align-items: center; gap: 4px; color: var(--txt2); font-size: var(--f-sec); }
  dt :global(.ok) { color: var(--ok); width: 14px; height: 14px; }
  dd { margin: 0; }
  dd small { display: block; color: var(--txt2); }
  .alerta { color: var(--atn); }
</style>
