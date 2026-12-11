<script lang="ts">
  import { lenguajeLlano } from '$lib/modulos/persistente/hechosActividadModelo';
  import { focoDialogo } from './focoDialogo';
  import { ETIQUETAS_ACCIONES, type AuditoriaEscucha } from '$lib/servicios/escucha';
  let { auditoria, cargandoAuditoria, alCerrar }: {
    auditoria: AuditoriaEscucha[];
    cargandoAuditoria: boolean;
    alCerrar: () => void;
  } = $props();
</script>

  <div class="modal-fondo" role="dialog" tabindex="-1" aria-modal="true" aria-labelledby="titulo-auditoria" use:focoDialogo={alCerrar}>
    <div class="modal-caja">
      <div class="modal-cab">
        <h3 id="titulo-auditoria">Auditoría de acciones</h3>
        <button type="button" class="b fantasma solo-icono" aria-label="Cerrar auditoría" onclick={alCerrar}>✕</button>
      </div>
      <div class="modal-cuerpo">
        {#if cargandoAuditoria}
          <p class="muted">Cargando registro…</p>
        {:else if auditoria.length === 0}
          <p class="muted">No hay acciones registradas para este reporte.</p>
        {:else}
          <table class="tabla-auditoria">
            <thead>
              <tr>
                <th>Acción</th>
                <th>Detalle</th>
                <th>Fecha y hora</th>
              </tr>
            </thead>
            <tbody>
              {#each auditoria as a (a.id)}
                <tr>
                  <td><b>{ETIQUETAS_ACCIONES[a.accion] || 'Acción completada'}</b></td>
                  <td>{lenguajeLlano(a.detalle || '—', 'La acción quedó registrada.')}</td>
                  <td class="mono">{new Date(a.creado).toLocaleString('es-CR')}</td>
                </tr>
              {/each}
            </tbody>
          </table>
        {/if}
      </div>
      <div class="modal-pie">
        <button type="button" class="b" onclick={alCerrar}>Cerrar</button>
      </div>
    </div>
  </div>
