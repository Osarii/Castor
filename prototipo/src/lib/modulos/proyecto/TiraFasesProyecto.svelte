<script lang="ts">
  import { colorEstado } from '$lib/ui/estadoColorModelo';
  import { progreso } from '$lib/ui/movimiento';
  import { abrirTareaTablero } from '$lib/shell/accionesSeccion';
  import { etiquetaEstadoTarea } from '../persistente/modelo';
  import type { segmentosProyecto } from './listaPaginaModelo';

  let { proyecto, fases, multiple = false }: { proyecto: string; multiple?: boolean; fases: ReturnType<typeof segmentosProyecto> } = $props();
  const valores = new Map<string, number>();

  const actual = $derived.by(() => {
    if (!fases.length) return undefined;
    return (
      fases.find(f => f.tono === 'atencion') ??
      fases.find(f => f.estado === 'en_curso') ??
      fases.find(f => f.tono === 'pendiente') ??
      fases.at(-1)
    );
  });

  function porcentajeDeFase(estado: string): number {
    if (estado === 'verificada') return 100;
    if (estado === 'esperando_aprobacion') return 90;
    if (estado === 'en_curso') return 50;
    if (estado === 'parcial' || estado === 'auditoria_incompleta') return 75;
    return 0;
  }

  const porcentaje = $derived(actual ? porcentajeDeFase(actual.estado) : 0);
</script>

{#if actual}
  {@const texto = `${actual.titulo} · Fase ${actual.numero} de ${fases.length} · ${etiquetaEstadoTarea(actual.estado)} (${porcentaje} %)`}
  <button
    type="button"
    class="avance-fase"
    style:--fase={colorEstado(actual.estado)}
    title={texto}
    aria-label={texto}
    onclick={() => abrirTareaTablero(proyecto, actual.tarea, actual.fase)}
  >
    <div class="meta">
      <span>Fase {actual.numero} de {fases.length} · {multiple ? actual.titulo : etiquetaEstadoTarea(actual.estado)}</span>
      <span class="pct">{porcentaje} %</span>
    </div>
    <span class="pista" aria-hidden="true">
      <span
        class="relleno"
        use:progreso={{ id: actual.id, valores, valor: porcentaje / 100, entrada: false, duracion: 0.24 }}
      ></span>
    </span>
  </button>
{:else}
  <span class="vacio">Sin fases registradas</span>
{/if}

<style>
  .avance-fase {
    display: grid;
    gap: 6px;
    width: 100%;
    padding: 4px 0;
    border: 0;
    background: transparent;
    color: var(--txt2);
    font-size: var(--f-sec);
    font-variant-numeric: tabular-nums;
    text-align: start;
    cursor: pointer;
  }
  .meta {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  .pct {
    font-weight: 600;
    color: var(--txt);
  }
  .pista {
    position: relative;
    display: block;
    width: 100%;
    height: 6px;
    border-radius: 999px;
    overflow: hidden;
    background: color-mix(in srgb, var(--txt) 14%, transparent);
  }
  .relleno {
    display: block;
    width: 100%;
    height: 100%;
    border-radius: inherit;
    background: var(--ok);
    transform-origin: left;
  }
  .vacio {
    color: var(--txt3);
    font-size: var(--f-sec);
  }
</style>
