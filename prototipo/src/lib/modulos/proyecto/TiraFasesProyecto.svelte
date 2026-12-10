<script lang="ts">
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { progreso } from '$lib/ui/movimiento';
  import { abrirTareaTablero } from '$lib/shell/accionesSeccion';
  import { etiquetaEstadoTarea } from '../persistente/modelo';
  import type { segmentosProyecto } from './listaPaginaModelo';
  let { proyecto, fases }: { proyecto: string; fases: ReturnType<typeof segmentosProyecto> } = $props();
  const valores = new Map<string, number>();
  const navegarFases = (nodo: HTMLElement) => navegarFilas(nodo, 'button', true);
  const verificadas = $derived(fases.filter(f => f.tono === 'verificada').length);
</script>

{#if fases.length}
  <div class="avance">
    <span>{verificadas} de {fases.length} {fases.length === 1 ? 'fase verificada' : 'fases verificadas'}</span>
    <div class="tira" use:navegarFases role="group" aria-label="Fases del proyecto">
      {#each fases as f (f.id)}
        {@const texto = `${f.titulo} · Fase ${f.numero} · ${etiquetaEstadoTarea(f.estado)}`}
        <button class="fila-vista segmento" data-tono={f.tono} title={texto} aria-label={texto}
          onclick={() => abrirTareaTablero(proyecto, f.tarea, f.fase)}>
          <span class="relleno" aria-hidden="true" use:progreso={{ id: f.id, valores, valor: Number(f.tono === 'verificada'), entrada: false, duracion: .16 }}></span>
        </button>
      {/each}
    </div>
  </div>
{:else}
  <span class="avance">Sin fases registradas</span>
{/if}

<style>
  .avance { display:grid; gap:4px; color:var(--txt2); font-size:var(--f-sec); font-variant-numeric:tabular-nums; }
  .tira { display:grid; gap:3px; grid-template-columns:repeat(auto-fit,minmax(18px,1fr)); }
  .segmento { position:relative; display:grid; align-items:center; border:0; padding:3px 0; min-height:22px; background:transparent; }
  .segmento::before,.relleno { grid-area:1 / 1; border-radius:var(--r-sm); height:6px; }
  .segmento::before { content:''; background:var(--linea2); }
  .segmento[data-tono='activa']::before { background:var(--traza-en-curso); }
  .segmento[data-tono='atencion']::before { background:var(--atn); }
  .segmento:hover { background:var(--hover); }
  .segmento:active { background:var(--sel); }
  .relleno { background:var(--ok); transform-origin:left; }
</style>
