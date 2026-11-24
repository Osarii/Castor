<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  import { ETIQUETAS_ESTADO, ETIQUETAS_TIPO, type ReporteEscucha } from '$lib/servicios/escucha';
  let { reportes, reportesFiltrados, cargando, seleccionadoId, seleccionarReporte, limpiarFiltros }: {
    reportes: ReporteEscucha[]; reportesFiltrados: ReporteEscucha[]; cargando: boolean; seleccionadoId: string | null;
    seleccionarReporte: (r: ReporteEscucha) => void; limpiarFiltros: () => void;
  } = $props();
</script>

<aside class="col-bandeja">
  <div class="bandeja-cab">
    <span class="mono">BANDEJA FDE</span>
    <span class="cuenta-badge">{reportesFiltrados.length}</span>
  </div>

  {#if cargando}
    <div class="estado-vacio">
      <Icono nombre="girando" />
      <p>Cargando reportes desde Supabase…</p>
    </div>
  {:else if reportesFiltrados.length === 0}
    <div class="estado-vacio">
      {#if reportes.length === 0}
        <Icono nombre="onda" />
        <b>Sin reportes todavía</b>
        <p>La bandeja está vacía. Puedes registrar uno con «Nuevo reporte».</p>
      {:else}
        <Icono nombre="buscar" />
        <b>Sin coincidencias</b>
        <p>Ningún reporte coincide con los filtros seleccionados.</p>
        <button type="button" class="b chico" onclick={limpiarFiltros}>Restablecer filtros</button>
      {/if}
    </div>
  {:else}
    <ul class="lista-reportes">
      {#each reportesFiltrados as r (r.id)}
        <li>
          <button
            type="button"
            class="tarjeta-reporte"
            class:activo={r.id === seleccionadoId}
            onclick={() => seleccionarReporte(r)}
          >
            <div class="tarjeta-top">
              <span class="id-ref mono">#{r.id.slice(0, 8)}</span>
              <span class="badge-tipo {r.kind}">{ETIQUETAS_TIPO[r.kind]}</span>
              <span class="badge-prioridad {r.priority}">{r.priority}</span>
            </div>
            <div class="tarjeta-titulo">{r.title}</div>
            <div class="tarjeta-pie">
              <span class="badge-estado {r.status}">{ETIQUETAS_ESTADO[r.status]}</span>
              {#if r.trabajo_id}
                <span class="badge-fiber" title="Trabajo creado en Supabase">
                  <Icono nombre="check" />Fiber
                </span>
              {/if}
              <span class="fecha-rel">{new Date(r.creado).toLocaleDateString('es', { day: 'numeric', month: 'short' })}</span>
            </div>
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</aside>
