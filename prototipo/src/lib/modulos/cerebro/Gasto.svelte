<script lang="ts">
  import { importeUSD } from './gasto';
  let { activo = $bindable(false), diario = $bindable(''), invocacion = $bindable(''),
    aceptado = $bindable(false), reservado = 0 }: {
      activo: boolean; diario: string; invocacion: string; aceptado: boolean; reservado: number;
    } = $props();
</script>

<fieldset class="gasto">
  <legend>Presupuesto estimado</legend>
  <label class="opcion"><input type="checkbox" bind:checked={activo} />Limitar presupuesto estimado en USD (solo Claude)</label>
  {#if activo}
    <p>Al activar este control, las misiones con Codex o Gravity se pausan antes de llamar a cualquier proveedor. Cada invocación de Claude reserva su importe completo; no se devuelve aunque falle o use menos. La última reserva se reduce al saldo disponible. El día se renueva a las 00:00 UTC.</p>
    <label>Presupuesto diario en USD<input type="text" inputmode="decimal" maxlength="10" required bind:value={diario} /></label>
    <label>Máximo estimado por invocación en USD<input type="text" inputmode="decimal" maxlength="10" required bind:value={invocacion} /></label>
    <label class="opcion"><input type="checkbox" required bind:checked={aceptado} />Acepto que Claude limita una estimación de API y puede superar este importe; no garantiza un tope de facturación ni cubre cobros de MCPs o servicios externos.</label>
    <p>Requiere Claude Code 2.1.217 o posterior. No detiene llamadas que ya comenzaron. Cambiar o apagar el control conserva las reservas del día.</p>
  {/if}
  {#if activo || reservado > 0}<p role="status">Presupuesto reservado hoy: {importeUSD(reservado)}. Es una asignación local, no un registro de cobros.</p>{/if}
</fieldset>

<style>
  .gasto { display:grid;gap:var(--s2);min-width:0;margin:0;padding:0;border:0;border-top:1px solid var(--linea); }
  legend { padding-inline-end: var(--s2); font-weight: 650; }
  p { margin:0;color:var(--txt2);font-size:var(--f-sec);line-height:1.5;overflow-wrap:anywhere;max-width:72ch; }
  label { display:grid;gap:6px;font-size:var(--f-sec);color:var(--txt2); }
  .opcion { display:flex;align-items:center;gap:10px;min-height:2.75rem;color:var(--txt); }
  input[type='checkbox'] { flex:none;accent-color:var(--pri); }
  input[type='text'] { width:100%;box-sizing:border-box;min-width:0;min-height:2.75rem;padding:8px 12px;border:1px solid var(--linea2);border-radius:var(--r-control);background:var(--campo);color:var(--txt);font:inherit; }
  input:focus-visible { outline:2px solid var(--focus-line);outline-offset:2px; }
  input:disabled { opacity:.6;cursor:default; }
</style>
