<script lang="ts">
  import { tick } from 'svelte';
  import type { RequisitoPlan, RevisionRequisitos, TipoRequisito } from '$lib/servicios/vistaFases';
  import { plegable } from '$lib/ui/transicion';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { agregarRequisito, editarRequisitos } from './requisitosPlanModelo';

  let { lista, ocupado, alCambiar }: {
    lista: RevisionRequisitos;
    ocupado: boolean;
    alCambiar: (requisitos: RequisitoPlan[]) => void;
  } = $props();
  const tipos: Record<TipoRequisito, string> = {
    funcion: 'Función', restriccion: 'Restricción', proceso: 'Proceso', exclusion: 'Exclusión',
  };
  const fragmentos = $derived(new Map(lista.fragmentos.map(f => [f.id, f])));
  const usados = $derived(new Set(lista.requisitos.flatMap(r => r.fragmentos)));
  const contexto = $derived(lista.contexto.filter(c => !usados.has(c.id)));
  let seccion: HTMLElement;
  const prefijo = $props.id();

  async function agregar(fragmento?: { id: string; texto: string }) {
    const nuevo = agregarRequisito(lista.requisitos, fragmento);
    alCambiar([...lista.requisitos, nuevo]);
    await tick();
    seccion.querySelector<HTMLTextAreaElement>(`textarea[data-requisito="${nuevo.id}"]`)?.focus();
  }

  async function quitar(id: string, indice: number) {
    alCambiar(editarRequisitos(lista.requisitos, id));
    await tick();
    const campos = seccion.querySelectorAll<HTMLTextAreaElement>('textarea[data-requisito]');
    (campos[Math.min(indice, campos.length - 1)] ?? seccion.querySelector<HTMLButtonElement>('.agregar'))?.focus();
  }

  function conservarTeclas(e: KeyboardEvent) {
    if (['ArrowUp', 'ArrowDown', 'Home', 'End', 'j', 'k'].includes(e.key)) e.stopPropagation();
  }
</script>

{#snippet origen(id: string)}
  {@const fragmento = fragmentos.get(id)}
  {#if fragmento}
    {#each fragmento.titulos as titulo}<p class="titulo-origen">{lista.titulos[titulo]?.trim()}</p>{/each}
    <p class="texto-origen">{fragmento.texto.trimEnd()}</p>
  {/if}
{/snippet}

<section class="requisitos" bind:this={seccion} aria-labelledby={prefijo + '-titulo'}>
  <h3 id={prefijo + '-titulo'}>Revisá los requisitos</h3>
  <p>Armar el plan lleva entre 3 y 8 consultas, sin contar correcciones. Si hay lotes, pueden ser más.</p>
  <ol aria-label="Requisitos del pedido" use:navegarFilas={'button[data-fila]'}>
    {#each lista.requisitos as requisito, i (requisito.id)}
      <li>
        <label for={prefijo + requisito.id}>Requisito {requisito.id}</label>
        <textarea id={prefijo + requisito.id} data-requisito={requisito.id} rows="2" value={requisito.texto}
          disabled={ocupado} onkeydown={conservarTeclas} oninput={(e) => alCambiar(editarRequisitos(lista.requisitos, requisito.id, { texto: e.currentTarget.value }))}></textarea>
        <div class="acciones-requisito">
          <label>Tipo <select value={requisito.tipo} disabled={ocupado} onkeydown={conservarTeclas}
            onchange={(e) => alCambiar(editarRequisitos(lista.requisitos, requisito.id, { tipo: e.currentTarget.value as TipoRequisito }))}>
            {#each Object.entries(tipos) as [valor, nombre]}<option value={valor}>{nombre}</option>{/each}
          </select></label>
          <button type="button" data-fila class="control-vista" aria-label={'Quitar ' + requisito.id} disabled={ocupado} onclick={() => quitar(requisito.id, i)}>Quitar</button>
        </div>
        {#if requisito.fragmentos.length}
          <details use:plegable>
            <summary>Ver {requisito.fragmentos.length === 1 ? 'el fragmento original' : 'los fragmentos originales'} de {requisito.id}</summary>
            {#each requisito.fragmentos as id (id)}{@render origen(id)}{/each}
          </details>
        {/if}
      </li>
    {/each}
  </ol>
  <button type="button" class="control-vista agregar" disabled={ocupado} onclick={() => agregar()}>Agregar requisito</button>
  <details use:plegable>
    <summary>Contexto ({contexto.length})</summary>
    <ul>
      {#each contexto as item (item.id)}
        {@const fragmento = fragmentos.get(item.id)}
        <li>
          {@render origen(item.id)}
          <p>{item.motivo}</p>
          {#if fragmento}<button type="button" class="control-vista" disabled={ocupado} aria-label={'Convertir ' + item.id + ' en requisito'} onclick={() => agregar(fragmento)}>Convertir en requisito</button>{/if}
        </li>
      {/each}
    </ul>
  </details>
</section>

<style>
  .requisitos, li { display: grid; gap: 8px; min-inline-size: 0; }
  h3 { margin: 0; font-family: var(--titulo); font-size: 1.5rem; color: var(--hoy-titulo); }
  p { margin: 0; color: var(--txt2); }
  ol, ul { display: grid; gap: 16px; margin: 0; padding: 0; list-style: none; }
  ul { margin-block-start: 8px; }
  label { color: var(--txt2); }
  textarea { inline-size: 100%; min-inline-size: 0; resize: vertical; }
  .acciones-requisito { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .agregar { justify-self: start; }
  summary { cursor: pointer; inline-size: fit-content; max-inline-size: 100%; }
  .titulo-origen, .texto-origen { overflow-wrap: anywhere; }
  .titulo-origen { font-weight: 600; margin-block-start: 6px; }
  .texto-origen { white-space: pre-wrap; }
  :is(button, summary, select, textarea):focus-visible { outline: 2px solid var(--hoy-titulo); outline-offset: 3px; }
</style>
