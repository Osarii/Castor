<script lang="ts">
  import FilaPagina from '$lib/ui/pagina/FilaPagina.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { ETIQUETAS_ESTADO, ETIQUETAS_TIPO, type ReporteEscucha } from '$lib/servicios/escucha';
  let { reportesFiltrados, cargando, mutando, seleccionadoId, seleccionarReporte, urge = false, etiqueta = 'Bandeja de reportes' }: {
    reportesFiltrados: ReporteEscucha[]; cargando: boolean; mutando: boolean; seleccionadoId: string | null;
    seleccionarReporte: (r: ReporteEscucha, puntero: boolean) => void;
    urge?: boolean;
    etiqueta?: string;
  } = $props();
  const fecha = new Intl.DateTimeFormat('es-CR', { day: 'numeric', month: 'short' });
</script>

<nav aria-label={etiqueta} aria-busy={cargando} use:navegarFilas>
  <ul class="lista-reportes">
    {#each reportesFiltrados as r (r.id)}
      {@const activa = r.id === seleccionadoId}
      <li class:activa aria-current={activa ? 'true' : undefined}>
        <FilaPagina
          nombre={r.title}
          estado={`${ETIQUETAS_TIPO[r.kind]} · ${ETIQUETAS_ESTADO[r.status]}${r.trabajo_id ? ' · Con trabajo' : ''}`}
          tono={r.status === 'resuelto' ? 'listo' : urge ? 'atencion' : 'pendiente'}
          dato={Number.isFinite(Date.parse(r.creado)) ? fecha.format(new Date(r.creado)) : undefined}
          urge={urge && !activa}
          disabled={mutando}
          onclick={e => seleccionarReporte(r, e.detail > 0)}
        />
      </li>
    {/each}
  </ul>
</nav>

<style>
  .lista-reportes { display: grid; gap: 2px; list-style: none; padding: 0; margin: 0; }
  li { border-radius: 12px; }
  li.activa :global(.fila-pagina) { background: var(--hoy-fila); }
  li :global(.fila-pagina .dato) { font-size: 13px; font-weight: 500; }
</style>
