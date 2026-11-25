<script lang="ts">
  import CuentasCodex from '$lib/modulos/persistente/CuentasCodex.svelte';
  import { crearServicioCuentasAgente } from '$lib/servicios/cuentasCodex';
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';
  const cuentasClaude = crearServicioCuentasAgente('claude');
  const cuentasAgy = crearServicioCuentasAgente('agy');
  let permitirLlavero = $state(false);
  let errorAjuste = $state('');
  let macOS = $state(false);
  onMount(async () => {
    macOS = await invoke<boolean>('sistema_macos').catch(() => false);
    if (macOS) permitirLlavero = await invoke<boolean>('claude_llavero').catch(() => false);
  });
  async function cambiarLlavero(event: Event) {
    const permitir = (event.currentTarget as HTMLInputElement).checked;
    try { await invoke('guardar_claude_llavero', { permitir }); permitirLlavero = permitir; errorAjuste = ''; }
    catch (e) { errorAjuste = String(e); }
  }
</script>

<div class="ajustes">
  <header><h1>Ajustes</h1><p>Agentes</p></header>
  {#if macOS}<section aria-labelledby="llavero-claude"><h2 id="llavero-claude">Acceso al llavero de Claude</h2><label><input type="checkbox" aria-label="Permitir que Claude use el llavero de macOS" checked={permitirLlavero} onchange={cambiarLlavero} /> Permitir que Claude use el llavero de macOS</label><p>Desactivado por defecto. Al activarlo, Claude podrá ejecutar <code>/usr/bin/security</code> dentro de su sandbox y acceder a credenciales disponibles para tu usuario en el llavero.</p>{#if errorAjuste}<p role="alert">No se pudo guardar el ajuste: {errorAjuste}</p>{/if}</section>{/if}
  <CuentasCodex />
  <CuentasCodex servicio={cuentasClaude} proveedor="Claude" titulo="Cuentas de Claude" limitacion="En macOS, Claude puede guardar OAuth en Keychain; CLAUDE_CONFIG_DIR separa configuración de archivo, pero no garantiza separar ese almacén del sistema." />
  <CuentasCodex servicio={cuentasAgy} proveedor="Gravity" titulo="Cuentas de Gravity" limitacion="agy no ofrece una ruta de configuración alternativa documentada. Castor solo intenta cambiar HOME; puede compartir sesión, llavero y APPDATA. La selección no garantiza aislamiento por cuenta." />
</div>

<style>
  .ajustes { display: grid; gap: 24px; }
  h1 { margin: 0 0 8px; font-size: 28px; }
  h2 { margin: 0 0 8px; font-size: 18px; }
  p { margin: 0; color: var(--txt2); font-size: 16px; }
</style>
