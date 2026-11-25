<script lang="ts">
  import CuentasCodex from '$lib/modulos/persistente/CuentasCodex.svelte';
  import { crearServicioCuentasAgente } from '$lib/servicios/cuentasCodex';
  const cuentasClaude = crearServicioCuentasAgente('claude');
  const cuentasAgy = crearServicioCuentasAgente('agy');
</script>

<div class="ajustes">
  <header><h1>Ajustes</h1><p>Agentes</p></header>
  <CuentasCodex />
  <CuentasCodex servicio={cuentasClaude} proveedor="Claude" titulo="Cuentas de Claude" limitacion="En macOS, Claude puede guardar OAuth en Keychain; CLAUDE_CONFIG_DIR separa configuración de archivo, pero no garantiza separar ese almacén del sistema." />
  <CuentasCodex servicio={cuentasAgy} proveedor="Gravity" titulo="Cuentas de Gravity" limitacion="agy no ofrece una ruta de configuración alternativa documentada. Castor solo intenta cambiar HOME; puede compartir sesión, llavero y APPDATA. La selección no garantiza aislamiento por cuenta." />
</div>

<style>
  .ajustes { display: grid; gap: 24px; }
  h1 { margin: 0 0 8px; font-size: 28px; }
  p { margin: 0; color: var(--txt2); font-size: 16px; }
</style>
