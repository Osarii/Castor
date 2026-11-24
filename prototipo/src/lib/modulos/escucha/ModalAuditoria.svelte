<script lang="ts">
  import { ETIQUETAS_ACCIONES, type AuditoriaEscucha } from '$lib/servicios/escucha';
  let { auditoria, cargandoAuditoria, onclose }: {
    auditoria: AuditoriaEscucha[]; cargandoAuditoria: boolean; onclose: () => void;
  } = $props();
</script>
  <div class="modal-fondo" role="dialog" aria-modal="true">
    <div class="modal-caja">
      <div class="modal-cab">
        <h3>Auditoría de acciones</h3>
        <button type="button" class="btn-cerrar" onclick={onclose}>✕</button>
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
                  <td><b>{ETIQUETAS_ACCIONES[a.accion] || a.accion}</b></td>
                  <td>{a.detalle || '—'}</td>
                  <td class="mono">{new Date(a.creado).toLocaleString('es')}</td>
                </tr>
              {/each}
            </tbody>
          </table>
        {/if}
      </div>
      <div class="modal-pie">
        <button type="button" class="btn-sec" onclick={onclose}>Cerrar</button>
      </div>
    </div>
  </div>

<style src="./ModalAuditoria.css"></style>
