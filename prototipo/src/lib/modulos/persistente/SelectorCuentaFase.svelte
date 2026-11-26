<script lang="ts">
  import type { CuentaCodex } from '$lib/servicios/cuentasCodex';

  let { fase, proveedor, cuentas, cuenta = $bindable(''), deshabilitado = false }: {
    fase: string; proveedor: string; cuentas: CuentaCodex[]; cuenta?: string; deshabilitado?: boolean;
  } = $props();
</script>

<label class="cuenta-fase">
  <span>Cuenta de {proveedor} para esta fase</span>
  <select aria-label={`Cuenta de ${proveedor} para la fase ${fase}`} bind:value={cuenta} disabled={deshabilitado}>
    <option value="">Automática (por defecto o reparto)</option>
    {#each cuentas as c (c.id)}<option value={c.id}>{c.nombre} · {c.sesion_iniciada ? 'Sesión iniciada' : c.detalle}</option>{/each}
  </select>
</label>

<style>
  .cuenta-fase { display: flex; flex-direction: column; gap: 4px; font-size: 0.75rem; color: var(--txt2); }
  select { min-height: 32px; border-radius: 8px; border: 1px solid var(--linea2); background: var(--campo); color: var(--txt); padding: 4px 8px; }
</style>
