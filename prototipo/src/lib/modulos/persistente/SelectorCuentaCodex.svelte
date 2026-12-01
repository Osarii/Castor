<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import { onMount } from 'svelte';
  import { servicioCuentasCodex, type CuentaCodex, type ServicioCuentasCodex } from '$lib/servicios/cuentasCodex';

  let {
    cuentaCodex = $bindable(''),
    proveedor = 'Codex',
    deshabilitado = false,
    servicio = servicioCuentasCodex,
  }: { cuentaCodex?: string; deshabilitado?: boolean; servicio?: ServicioCuentasCodex; proveedor?: string } = $props();

  let cuentas = $state<CuentaCodex[]>([]);
  let cargando = $state(true);
  let error = $state('');
  const elegida = $derived(cuentas.find((c) => c.elegida));

  async function cargar() {
    cargando = true;
    error = '';
    try { cuentas = await servicio.listar(); }
    catch { error = 'No se pudieron cargar las cuentas. Puedes reintentar o usar la cuenta por defecto.'; }
    finally { cargando = false; }
  }

  onMount(() => { void cargar(); });
</script>

<div class="selector-cuenta">
  <label>
    <span>Cuenta de {proveedor} (opcional)</span>
    <select aria-label={`Cuenta de ${proveedor}`} bind:value={cuentaCodex} disabled={deshabilitado || cargando}>
      <option value="">Por defecto de Quimera{elegida ? ` · ${elegida.nombre}` : ''}</option>
      {#each cuentas as cuenta (cuenta.id)}
        <option value={cuenta.id}>{cuenta.nombre} · {cuenta.sesion_iniciada ? 'Sesión iniciada' : 'Sin sesión'}</option>
      {/each}
    </select>
  </label>
  <p>Se aplica a los roles que usen {proveedor} en este objetivo. Gestiona las cuentas en Ajustes · Agentes.</p>
  {#if cargando}<p role="status">Cargando cuentas…</p>
  {:else if error}<p transition:suave|global class="error" role="alert">{error} <button type="button" disabled={deshabilitado} onclick={cargar}>Reintentar</button></p>
  {:else if cuentas.length === 0}<p>No hay cuentas disponibles. Crea una en Ajustes · Agentes o conserva el comportamiento por defecto.</p>{/if}
</div>

<style>
  .selector-cuenta, label { display: grid; gap: 8px; min-width: 0; }
  label { font-size: 0.875rem; font-weight: 600; color: var(--txt); }
  select { width: 100%; min-width: 0; min-height: 36px; border: 1px solid var(--linea2); border-radius: 8px; background: var(--campo); color: var(--txt); padding: 8px; font: 0.875rem var(--sans); }
  p { margin: 0; font-size: 0.75rem; line-height: 1.45; color: var(--txt2); }
  .error { color: var(--rojo); }
  button { font: inherit; text-decoration: underline; text-underline-offset: 3px; }
  select:focus-visible, button:focus-visible { outline: 2px solid var(--focus-line); outline-offset: 2px; }
  select:disabled, button:disabled { opacity: .55; }
</style>
