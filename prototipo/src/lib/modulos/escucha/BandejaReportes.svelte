<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { ETIQUETAS_ESTADO, ETIQUETAS_TIPO, type ReporteEscucha } from '$lib/servicios/escucha';
  let { reportesFiltrados, cargando, mutando, seleccionadoId, seleccionarReporte }: {
    reportesFiltrados: ReporteEscucha[]; cargando: boolean; mutando: boolean; seleccionadoId: string | null;
    seleccionarReporte: (r: ReporteEscucha, puntero: boolean) => void;
  } = $props();
  const fecha = new Intl.DateTimeFormat('es-CR', { day: 'numeric', month: 'short' });
</script>

<nav aria-label="Bandeja de reportes" aria-busy={cargando} use:navegarFilas>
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
</nav>

<style>
  ul { list-style:none; padding:0; margin:0; }
  .reporte { padding-block:3px; }
  .reporte .fila-principal { display:grid; gap:2px; }
  .reporte strong { overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  time { color:var(--txt2); font-size:var(--f-sec); font-variant-numeric:tabular-nums; white-space:nowrap; }
</style>
