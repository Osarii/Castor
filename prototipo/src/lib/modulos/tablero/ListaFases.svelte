<script lang="ts">
  import FiguraProyecto from '$lib/modulos/hoy/FiguraProyecto.svelte';
  import type { ObjetivoResumido } from '$lib/servicios/planVivo';
  import { desde, desdeRelativo } from '$lib/ui/movimiento';
  import { estadoTareaTablero, ladosTarea, lineaTarea, resumenAlDia, type FilaTablero } from './fasesModelo';
  import type { filtrarTablero } from './tableroModelo';

  type Vista = ReturnType<typeof filtrarTablero>;
  type Proyecto = Vista['sinTareas'][number];

  let { vista, resumidos, elegida, cargadas, alElegir, alAbrirProyecto, alMenu }: {
    vista: Vista;
    resumidos: ReadonlyMap<string, ObjetivoResumido>;
    elegida?: string;
    /** Con las tareas sin cargar no se puede afirmar que un proyecto no tiene. */
    cargadas: boolean;
    alElegir: (id: string) => void;
    alAbrirProyecto: (proyecto: string) => void;
    alMenu: (proyecto: string, evento: MouseEvent) => void;
  } = $props();

  const visibles = $derived([
    ...vista.grupos.map(g => g.proyecto.id),
    ...vista.sinTareas.map(p => p.id),
  ]);
  // Una sola fila entra en el orden del tabulador; las flechas recorren las demás.
  const enfocable = $derived(elegida && visibles.includes(elegida) ? elegida : visibles[0]);

  // Al cambiar de estado un proyecto cambia de lugar: las filas se deslizan. Al buscar o filtrar no, porque la lista es otra.
  let lista: HTMLElement | undefined;
  let lugares: Map<Element, number> | undefined;
  const orden = $derived([...vista.grupos.map(g => g.proyecto.id), ...vista.sinTareas.map(p => p.id)].join('\n'));
  $effect.pre(() => {
    void orden;
    lugares = lista && new Map([...lista.children].map(el => [el, (el as HTMLElement).offsetTop]));
  });
  let anteriores: string[] = [];
  $effect(() => {
    const ids = orden.split('\n'), antes = anteriores;
    anteriores = ids;
    if (!lugares || ids.length !== antes.length || !ids.every(id => antes.includes(id))) return;
    const movidas = ([...lista!.children] as HTMLElement[]).flatMap(el => {
      const y = (lugares!.get(el) ?? el.offsetTop) - el.offsetTop;
      return y ? [desdeRelativo(el, { y }, { dur: .5, curva: 'power3.out' })] : [];
    });
    return () => movidas.forEach(m => m.matar());
  });

  function entrar(lista: HTMLElement) {
    const entrada = desde([...lista.children] as HTMLElement[], { y: 8, opacidad: 0 }, { dur: .32, curva: 'power3.out', escalonar: { cada: .035 } });
    return { destroy: () => entrada.matar() };
  }
</script>

{#snippet filaTarea(fila: FilaTablero, proyecto: Proyecto)}
  {@const fases = fila.fases}
  {@const resumen = resumidos.get(fila.tarea.id)}
  {@const estado = estadoTareaTablero(fila, resumen)}
  {@const linea = lineaTarea(estado, fases, resumenAlDia(estado, resumen))}
  <button type="button" class="fila-fases" data-fila tabindex={proyecto.id === enfocable ? 0 : -1}
    aria-current={proyecto.id === elegida ? 'true' : undefined}
    onclick={() => alElegir(proyecto.id)} onfocus={() => alElegir(proyecto.id)}
    ondblclick={() => alAbrirProyecto(proyecto.id)} oncontextmenu={e => alMenu(proyecto.id, e)}>
    <FiguraProyecto lados={ladosTarea(fases)} tamano={42} />
    <span class="identidad-fila">
      <strong>{proyecto.nombre}</strong>
      <small data-tono={linea.tono}>{linea.texto}</small>
    </span>
    {#if fila.total}<span class="cuenta-fila" aria-label={`${fila.verificadas} de ${fila.total} fases verificadas`}>{fila.verificadas}/{fila.total}</span>{/if}
  </button>
{/snippet}

<ul class="filas-proyectos" bind:this={lista} use:entrar>
  {#each vista.grupos as grupo (grupo.proyecto.id)}
    <li>
      {@render filaTarea({ ...grupo.principal, total: grupo.total, verificadas: grupo.verificadas }, grupo.proyecto)}
    </li>
  {/each}
  {#each vista.sinTareas as proyecto (proyecto.id)}
    <li>
      <button type="button" class="fila-fases" data-fila tabindex={proyecto.id === enfocable ? 0 : -1} aria-current={proyecto.id === elegida ? 'true' : undefined}
        onclick={() => alElegir(proyecto.id)} onfocus={() => alElegir(proyecto.id)}
        ondblclick={() => alAbrirProyecto(proyecto.id)} oncontextmenu={e => alMenu(proyecto.id, e)}>
        <FiguraProyecto lados={ladosTarea([])} tamano={42} />
        <span class="identidad-fila"><strong>{proyecto.nombre}</strong><small>{cargadas ? 'Sin fases todavía' : 'Tareas aún sin cargar'}</small></span>
      </button>
    </li>
  {/each}
</ul>

<style>
  ul { margin:0; padding:0; list-style:none; }
  .filas-proyectos { padding-bottom:16px; }
  .fila-fases { display:grid; grid-template-columns:auto minmax(0, 1fr) auto; align-items:center; gap:14px; inline-size:100%; min-height:60px; padding:0 14px 0 12px; border-radius:12px; text-align:start; }
  .fila-fases:hover { background:var(--hoy-fila); }
  .fila-fases[aria-current] { background:var(--hoy-suave); }
  button:focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:-2px; }
  .identidad-fila { display:grid; min-width:0; }
  .identidad-fila :is(strong, small) { overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  strong { color:var(--txt); font-size:17px; font-weight:600; line-height:1.3; }
  small { color:var(--txt2); font-size:14px; }
  small[data-tono='curso'] { color:var(--hoy-verde); }
  small[data-tono='atencion'] { color:var(--hoy-rojo-texto); }
  .cuenta-fila { color:var(--txt2); font-size:17px; font-weight:600; font-variant-numeric:tabular-nums; }

  /* En la ventana chica el estado ocupa todo el renglón de abajo y se lee completo. */
  @container fases (max-width: 960px) {
    .fila-fases { align-content:center; gap:0 11px; padding-inline:10px; }
    .identidad-fila { display:contents; }
    .fila-fases > :global(canvas) { grid-row:1 / 3; }
    strong { grid-area:1 / 2; align-self:end; }
    .cuenta-fila { grid-area:1 / 3; align-self:end; line-height:1.3; }
    small { grid-area:2 / 2 / 3 / 4; align-self:start; }
  }
</style>
