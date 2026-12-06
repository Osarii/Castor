<script lang="ts">
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { ETIQUETAS_ESTADO, ETIQUETAS_TIPO, type ReporteEscucha } from '$lib/servicios/escucha';
  let { reportes, reportesFiltrados, cargando, cargado, mutando, seleccionadoId, seleccionarReporte, limpiarFiltros }: {
    reportes: ReporteEscucha[]; reportesFiltrados: ReporteEscucha[]; cargando: boolean; cargado: boolean; seleccionadoId: string | null;
    mutando: boolean;
    seleccionarReporte: (r: ReporteEscucha, puntero: boolean) => void; limpiarFiltros: () => void;
  } = $props();
  const fecha = new Intl.DateTimeFormat('es-CR', { day: 'numeric', month: 'short' });
</script>

<aside class="lateral-escritorio" aria-label="Bandeja de reportes" aria-busy={cargando} use:navegarFilas>
  <h3 class="titulo-lista-escritorio">Bandeja · {reportesFiltrados.length}</h3>
  {#if cargando && !cargado}
    <CargaEscritorio mensaje="Cargando reportes…" />
  {:else if cargado && reportes.length && !reportesFiltrados.length}
    <p class="estado-escritorio" role="status">Sin coincidencias.</p>
    <button type="button" class="control-vista" onclick={limpiarFiltros}>Restablecer filtros</button>
  {:else}
    <ul>
      {#each reportesFiltrados as r (r.id)}
        <li>
          <button type="button" class="fila-escritorio reporte" data-fila
            aria-current={r.id === seleccionadoId ? 'true' : undefined} aria-disabled={mutando || undefined}
            onclick={e => seleccionarReporte(r, e.detail > 0)}>
            <Icono nombre={r.trabajo_id ? 'maletin' : 'chat'} />
            <span class="fila-principal"><strong title={r.title}>{r.title}</strong><small>{ETIQUETAS_TIPO[r.kind]} · {ETIQUETAS_ESTADO[r.status]}</small></span>
            {#if Number.isFinite(Date.parse(r.creado))}<time datetime={r.creado}>{fecha.format(new Date(r.creado))}</time>{/if}
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</aside>

<style>
  ul { list-style:none; padding:0; margin:0; }
  .reporte { padding-block:3px; }
  .reporte .fila-principal { display:grid; gap:2px; }
  .reporte strong { overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  time { color:var(--txt2); font-size:var(--f-sec); font-variant-numeric:tabular-nums; white-space:nowrap; }
</style>
