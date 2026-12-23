<script lang="ts">
  import { tick } from 'svelte';
  import type { FasePrevista, FueraPlan, PuntoPlan } from '$lib/servicios/vistaFases';
  import { plegable } from '$lib/ui/transicion';
  import { asignarPunto, recuperarPunto, resumenCobertura, retirarPunto, type RevisionCobertura } from './coberturaPlanModelo';

  let { revision, fases, ocupado, alCambiar }: {
    revision: RevisionCobertura;
    fases: FasePrevista[];
    ocupado: boolean;
    alCambiar: (revision: RevisionCobertura, fases: FasePrevista[]) => void;
  } = $props();

  const TIPOS: Record<FueraPlan['tipo'], string> = { contexto: 'Contexto', proceso: 'Forma de trabajo', exclusion: 'Exclusión' };
  const resumen = $derived(resumenCobertura(revision, fases));
  const puntos = $derived(new Map(revision.plan.puntos.map(p => [p.id, p])));
  let destinos = $state<Record<string, string>>({});
  let seccion: HTMLElement;
  let estado: HTMLElement;
  const prefijo = $props.id();

  async function aplicar(boton: HTMLElement, siguiente: { revision: RevisionCobertura; fases: FasePrevista[] }) {
    const lista = boton.closest('ul')?.dataset.lista;
    const indice = [...(boton.closest('ul')?.children ?? [])].indexOf(boton.closest('li')!);
    alCambiar(siguiente.revision, siguiente.fases);
    await tick();
    // El foco sigue en la misma lista; si se vació, pasa al resumen.
    const filas = seccion.querySelectorAll<HTMLElement>(`ul[data-lista="${lista}"] > li`);
    const control = filas[Math.min(indice, filas.length - 1)]?.querySelector<HTMLElement>('select, button');
    (control ?? estado).focus();
  }
</script>

{#snippet texto(punto: PuntoPlan)}
  {#each punto.titulos as titulo}<p class="titulo-origen">{revision.plan.titulos[titulo]?.replace(/^#+\s*/, '').trim()}</p>{/each}
  <p class="texto-origen">{punto.texto.trim()}</p>
{/snippet}

{#snippet asignar(id: string)}
  <label for={prefijo + id}>Fase para {id}</label>
  <select id={prefijo + id} bind:value={() => destinos[id] ?? '', (v) => (destinos[id] = v)} disabled={ocupado}>
    <option value="">Elegí una fase</option>
    {#each fases as fase, i (fase.id)}<option value={fase.id}>{i + 1}. {fase.titulo}</option>{/each}
  </select>
  <button type="button" class="control-vista" aria-label={`Asignar ${id} a la fase elegida`}
    disabled={ocupado || !fases.some(f => f.id === destinos[id])}
    onclick={(e) => void aplicar(e.currentTarget, asignarPunto(revision, fases, id, destinos[id]))}>Asignar</button>
{/snippet}

<section class="puntos" bind:this={seccion} aria-label="Puntos del pedido">
  <p class="resumen" role="status" tabindex="-1" bind:this={estado}>{resumen.cubiertos} de {resumen.total} puntos del pedido cubiertos</p>
  {#if revision.plan.aviso}<p>{revision.plan.aviso}</p>{/if}
  {#if resumen.faltan.length}
    <h4>Falta resolver</h4>
    <p>Asigná cada punto a una fase o retiralo. No usa otra consulta.</p>
    <ul data-lista="faltan">
      {#each resumen.faltan as punto (punto.id)}
        <li>
          {@render texto(punto)}
          <div class="acciones">
            {@render asignar(punto.id)}
            <button type="button" class="control-vista" aria-label={'Retirar ' + punto.id} disabled={ocupado}
              onclick={(e) => void aplicar(e.currentTarget, { revision: retirarPunto(revision, punto.id), fases })}>Retirar</button>
          </div>
        </li>
      {/each}
    </ul>
  {/if}
  {#if revision.plan.fuera.length}
    <details use:plegable>
      <summary>Fuera de las fases ({revision.plan.fuera.length})</summary>
      <ul data-lista="fuera">
        {#each revision.plan.fuera as item (item.id)}
          {@const punto = puntos.get(item.id)}
          {#if punto}
            <li>
              {@render texto(punto)}
              <p>{TIPOS[item.tipo]} · {item.motivo}</p>
              <div class="acciones">{@render asignar(item.id)}</div>
            </li>
          {/if}
        {/each}
      </ul>
    </details>
  {/if}
  {#if revision.retirados.length}
    <details use:plegable>
      <summary>Retirados ({revision.retirados.length})</summary>
      <ul data-lista="retirados">
        {#each revision.retirados as id (id)}
          {@const punto = puntos.get(id)}
          {#if punto}
            <li>
              {@render texto(punto)}
              <div class="acciones"><button type="button" class="control-vista" aria-label={'Recuperar ' + id} disabled={ocupado}
                onclick={(e) => void aplicar(e.currentTarget, { revision: recuperarPunto(revision, id), fases })}>Recuperar</button></div>
            </li>
          {/if}
        {/each}
      </ul>
    </details>
  {/if}
</section>

<style>
  .puntos, li { display: grid; gap: 8px; min-inline-size: 0; }
  p, h4 { margin: 0; }
  p { font-size: .8125rem; color: var(--txt2); overflow-wrap: anywhere; }
  .resumen { font-size: 1rem; font-weight: 600; color: var(--hoy-titulo); }
  h4 { font-size: .875rem; color: var(--hoy-rojo-texto); }
  ul { display: grid; gap: 16px; margin: 0; padding: 0; list-style: none; }
  details ul { margin-block-start: 8px; }
  .titulo-origen { font-weight: 600; }
  .texto-origen { color: var(--txt); white-space: pre-wrap; }
  .acciones { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  label { font-size: .8125rem; color: var(--txt2); }
  select {
    flex: 1 1 180px; min-inline-size: 0; max-inline-size: 320px; padding: 6px 8px; font: inherit; color: var(--txt);
    background: var(--campo); border: 1px solid var(--linea2); border-radius: var(--r-sm);
  }
  summary { cursor: pointer; inline-size: fit-content; max-inline-size: 100%; font-size: .8125rem; }
  :is(button, summary, select, .resumen):focus-visible { outline: 2px solid var(--hoy-titulo); outline-offset: 3px; }
</style>
