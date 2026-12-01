<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import { onMount } from 'svelte';
  import { crearServicioCuentasAgente, type ProveedorCuenta, type CuentaCodex } from '$lib/servicios/cuentasCodex';
  let { proveedor, cuenta = $bindable(''), deshabilitado = false }: { proveedor: ProveedorCuenta; cuenta?: string; deshabilitado?: boolean } = $props();
  const servicio = $derived(crearServicioCuentasAgente(proveedor));
  const nombre = $derived(proveedor === 'claude' ? 'Claude' : 'Gravity');
  let cuentas = $state<CuentaCodex[]>([]); let cargando = $state(true); let error = $state('');
  async function cargar() { cargando = true; error = ''; try { cuentas = await servicio.listar(); } catch { error = `No se pudieron cargar las cuentas de ${nombre}. Puedes reintentar o usar la cuenta por defecto.`; } finally { cargando = false; } }
  onMount(() => { void cargar(); });
</script>
<div class="selector">
  <label><span>Cuenta de {nombre} (opcional)</span><select aria-label={`Cuenta de ${nombre}`} bind:value={cuenta} disabled={deshabilitado || cargando}>
    <option value="">Por defecto de Quimera</option>{#each cuentas as c (c.id)}<option value={c.id}>{c.nombre} · {c.sesion_iniciada ? 'Sesión iniciada' : c.detalle}</option>{/each}
  </select></label>
  {#if cargando}<p role="status">Cargando cuentas de {nombre}…</p>{:else if error}<p transition:suave|global role="alert">{error} <button type="button" onclick={cargar} disabled={deshabilitado}>Reintentar</button></p>{:else if !cuentas.length}<p>No hay cuentas creadas. Puedes gestionarlas en Ajustes · Agentes.</p>{/if}
</div>
<style>.selector,label{display:grid;gap:8px;min-width:0}label{font-size: 0.875rem;font-weight:600;color:var(--txt)}select{min-height:36px;border:1px solid var(--linea2);border-radius:8px;background:var(--campo);color:var(--txt);padding:8px;font: 0.875rem var(--sans)}p{margin:0;font-size: 0.75rem;color:var(--txt2)}button{text-decoration:underline}select:focus-visible,button:focus-visible{outline:2px solid var(--focus-line);outline-offset:2px}</style>
