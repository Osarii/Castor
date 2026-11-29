<script lang="ts">
  import GrupoAjustes from './GrupoAjustes.svelte';
  import Accesibilidad from './Accesibilidad.svelte';
  import { panda, guardarPanda } from '$lib/modulos/asistente/preferencias.svelte';
  import Correo from './Correo.svelte';
  import SelectorFondo from '$lib/shell/SelectorFondo.svelte';
  import CuentasCodex from '$lib/modulos/persistente/CuentasCodex.svelte';
  import PanelConsumo from './PanelConsumo.svelte';
  import { crearServicioCuentasAgente } from '$lib/servicios/cuentasCodex';
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';
  import { isPermissionGranted } from '@tauri-apps/plugin-notification';
  import { avisosActivos, fijarAvisosActivos, permisoAvisos as pedirPermisoAvisos } from '$lib/servicios/vigilanteAvisos';
  const cuentasClaude = crearServicioCuentasAgente('claude');
  const cuentasAgy = crearServicioCuentasAgente('agy');
  let permitirLlavero = $state(false);
  let errorAjuste = $state('');
  let macOS = $state(false);
  let concurrencia = $state(1);
  let avisos = $state(true);
  let permitidos = $state<boolean | null>(null);
  onMount(async () => {
    macOS = await invoke<boolean>('sistema_macos').catch(() => false);
    concurrencia = await invoke<number>('concurrencia_fases_global').catch(() => 1);
    if (macOS) permitirLlavero = await invoke<boolean>('claude_llavero').catch(() => false);
    avisos = avisosActivos();
    permitidos = await isPermissionGranted().catch(() => null);
  });
  async function cambiarAvisos(event: Event) {
    avisos = (event.currentTarget as HTMLInputElement).checked;
    fijarAvisosActivos(avisos);
    if (avisos) permitidos = await pedirPermisoAvisos();
  }
  async function cambiarLlavero(event: Event) {
    const permitir = (event.currentTarget as HTMLInputElement).checked;
    try { await invoke('guardar_claude_llavero', { permitir }); permitirLlavero = permitir; errorAjuste = ''; }
    catch (e) { errorAjuste = String(e); }
  }
  async function cambiarConcurrencia(event: Event) {
    const maximo = Number((event.currentTarget as HTMLInputElement).value);
    if (!Number.isInteger(maximo) || maximo < 1 || maximo > 4) { errorAjuste = 'Usa un entero entre 1 y 4.'; return; }
    try { await invoke('guardar_concurrencia_fases_global', { maximo }); concurrencia = maximo; errorAjuste = ''; }
    catch (e) { errorAjuste = String(e); }
  }
</script>

<div class="ajustes">
  <header><h1>Ajustes</h1><p>Cuenta, apariencia y agentes</p></header>
  {#if errorAjuste}<p role="alert">No se pudo guardar el ajuste: {errorAjuste}</p>{/if}
  <GrupoAjustes abierto icono="usuario" titulo="Cuenta y correo"><Correo /></GrupoAjustes>
  <GrupoAjustes abierto icono="sol" titulo="Tu espacio"><SelectorFondo /><Accesibilidad /></GrupoAjustes>
  <GrupoAjustes icono="usuario" titulo="Panda asistente">
    <section aria-label="Panda asistente">
      <h2>Tu panda rojo</h2>
      <label><input type="checkbox" checked={panda.pasear} onchange={(e) => guardarPanda({ pasear: e.currentTarget.checked })} /> Pasear por el escritorio</label>
      <label><input type="checkbox" checked={panda.reacciones} onchange={(e) => guardarPanda({ reacciones: e.currentTarget.checked })} /> Reaccionar a tareas y fases cargadas</label>
      <label><input type="checkbox" checked={panda.oculto} onchange={(e) => guardarPanda({ oculto: e.currentTarget.checked })} /> Ocultar el panda</label>
      <p>Con el panda oculto puedes usar el acceso «Asistente» o Ctrl/⌘ + Alt + P. Al escribir o reducir movimiento se queda quieto.</p>
      {#if !panda.guardado}<p role="status">El cambio se aplica en esta sesión; no se pudo guardar en este equipo.</p>{/if}
    </section>
  </GrupoAjustes>
  <GrupoAjustes abierto icono="nodo" titulo="Agentes y ejecución">
  <section aria-labelledby="concurrencia-global"><h2 id="concurrencia-global">Concurrencia máxima global de fases</h2><label>Fases simultáneas (1 a 4)<input type="number" min="1" max="4" step="1" aria-label="Concurrencia máxima global de fases" value={concurrencia} onchange={cambiarConcurrencia} /></label><p>El límite global se combina con el máximo definido en cada objetivo.</p></section>
  <CuentasCodex />
  <CuentasCodex servicio={cuentasClaude} proveedor="Claude" titulo="Cuentas de Claude" limitacion="En macOS, Claude puede guardar OAuth en Keychain; CLAUDE_CONFIG_DIR separa configuración de archivo, pero no garantiza separar ese almacén del sistema." />
  <CuentasCodex servicio={cuentasAgy} proveedor="Gravity" titulo="Cuentas de Gravity" limitacion="agy no ofrece una ruta de configuración alternativa documentada. Quimera solo intenta cambiar HOME; puede compartir sesión, llavero y APPDATA. La selección no garantiza aislamiento por cuenta." />
  </GrupoAjustes>
  <GrupoAjustes icono="campana" titulo="Avisos y permisos">
  <section aria-labelledby="avisos-sistema"><h2 id="avisos-sistema">Avisos del sistema</h2><label><input type="checkbox" checked={avisos} onchange={cambiarAvisos} /> Avisar cuando una fase o un objetivo termine o necesite atención</label>{#if permitidos === false}<p>El sistema no ha concedido permiso para avisos. Si lo denegaste, actívalo en los ajustes del sistema.</p>{/if}</section>
  {#if macOS}<section aria-labelledby="llavero-claude"><h2 id="llavero-claude">Acceso al llavero de Claude</h2><label><input type="checkbox" aria-label="Permitir que Claude use el llavero de macOS" checked={permitirLlavero} onchange={cambiarLlavero} /> Permitir que Claude use el llavero de macOS</label><p>Desactivado por defecto. Al activarlo, Claude podrá ejecutar <code>/usr/bin/security</code> dentro de su sandbox y acceder a credenciales disponibles para tu usuario en el llavero.</p></section>{/if}
  </GrupoAjustes>
  <GrupoAjustes icono="onda" titulo="Consumo de IA"><PanelConsumo /></GrupoAjustes>
</div>

<style>
  .ajustes { display: grid; gap: 20px; max-width: 1040px; margin: 0 auto; padding: 12px 0 32px; }
  .ajustes > header { padding:8px 0 20px;border-bottom:1px solid var(--linea); }
  .ajustes section { background: var(--panel); border: 1px solid var(--linea); border-radius: 11px; box-shadow: var(--sombra-tarjeta); padding: 24px; }
  .ajustes label { display: flex; align-items: center; flex-wrap: wrap; gap: 12px; margin: 16px 0 12px; font-size: 0.8125rem; }
  .ajustes input[type="number"] { border: 1px solid var(--linea2); border-radius: 8px; background: var(--campo); color: var(--txt); padding: 8px 10px; width: 80px; }
  .ajustes input[type="checkbox"] { width: 16px; height: 16px; }
  .ajustes [role="alert"] { color: var(--rojo); margin-top: 12px; }
  @media(max-width:720px) { .ajustes section { padding: 16px; } }
  h1 { margin: 0 0 8px; font-size: 1.75rem; }
  h2 { margin: 0 0 8px; font-size: 1rem; }
  p { margin: 0; color: var(--txt2); font-size: 0.8125rem; line-height: 1.65; }
</style>
