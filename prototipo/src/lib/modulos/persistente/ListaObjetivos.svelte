<script lang="ts">
  import { colorEstado } from '$lib/ui/estadoColorModelo';
  import Icono from '$lib/ui/Icono.svelte';
  import { requiereAtencionOperador, etiquetaEstadoObjetivo } from './modelo';
  import type { ObjetivoPersistente } from './contrato';
  let { objetivosFiltrados, seleccionado, seleccionadoId = $bindable() }: {
    objetivosFiltrados: ObjetivoPersistente[];
    seleccionado: ObjetivoPersistente | null;
    seleccionadoId: string | null;
  } = $props();
</script>

<section class="objetivos" aria-label="Objetivos">
  <h3>Objetivos <span class="pildora-vista">{objetivosFiltrados.length}</span></h3>
  <ul>
    {#each objetivosFiltrados as o (o.id)}
      {@const urgente = requiereAtencionOperador(o)}
      {@const verificadas = o.tareas.filter(t => t.estado === 'verificada').length}
      <li>
        <button type="button" class="fila-vista" aria-pressed={seleccionado?.id === o.id}
          title={`${o.titulo} · ${o.id.slice(0, 8)} · ${verificadas}/${o.tareas.length} tareas verificadas · ${o.politica.modo}`}
          onclick={() => (seleccionadoId = o.id)}>
          {#if urgente}<span class="urgente" aria-label="Requiere atención del operador" role="img"><Icono nombre="alerta" /></span>{/if}
          <span class="datos"><strong>{o.titulo}</strong><small>{o.id.slice(0, 8)} · {verificadas}/{o.tareas.length} tareas verificadas · {o.politica.modo}</small></span>
          <span class="pildora-vista" style:color={colorEstado(o.estado)}>{etiquetaEstadoObjetivo(o.estado)}</span>
        </button>
      </li>
    {/each}
  </ul>
</section>

<style>
  .objetivos { min-width:0; padding-inline:4px; border-inline-end:1px solid var(--borde-vista); }
  h3 { display:flex; align-items:center; gap:6px; margin:0; min-height:32px; padding-inline:6px; font-size:var(--f-sec); }
  ul { list-style:none; padding:0; margin:0; }
  button { display:flex; align-items:center; gap:5px; width:100%; min-height:36px; padding:0 6px; text-align:left; border-radius:var(--r-sm); }
  .datos { display:grid; flex:1; min-width:0; line-height:1.2; }
  .datos :is(strong, small), .pildora-vista { overflow:hidden; white-space:nowrap; text-overflow:ellipsis; }
  .pildora-vista { display:block; max-width:45%; }
  small { color:var(--txt2); font-size:var(--f-etiqueta); }
  .urgente { color:var(--atn); flex:none; }
  @container objetivos (max-width:520px) { .objetivos { border-inline-end:0; border-bottom:1px solid var(--borde-vista); padding-block-end:5px; } }
</style>
