<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { crearServicioCuentasAgente } from '$lib/servicios/cuentasCodex';
  import { consultarRegistro } from '$lib/servicios/registroAgentes';
  import CuentasCodex from '../persistente/CuentasCodex.svelte';
  import ApiKeys from './ApiKeys.svelte';
  import PanelCuotas from '../cuotas/PanelCuotas.svelte';
  import DetalleTecnico from '../persistente/DetalleTecnico.svelte';

  const claude = crearServicioCuentasAgente('claude');
  const antigravity = crearServicioCuentasAgente('agy');
  let { mac }: { mac: boolean } = $props();
  let consulta = $state(0);
  const gemini = $derived.by(() => { void consulta; return consultarRegistro().then(filas => filas.find(a => a.id === 'gemini')); });
  let iniciando = $state(false), error = $state(''), aviso = $state('');

  async function iniciarGemini() {
    iniciando = true; error = ''; aviso = '';
    try {
      await invoke('gemini_iniciar_sesion');
      aviso = 'Sigue las instrucciones de Gemini CLI en la terminal para iniciar sesión.';
    } catch (e) { error = String(e); }
    finally { iniciando = false; }
  }
</script>

<div class="cuentas vista-escritorio">
  <div class="sesiones">
    <h2>Sesiones de agentes</h2>
    <section aria-label="Codex"><CuentasCodex /></section>
    <section aria-label="Claude Code"><CuentasCodex servicio={claude} proveedor="claude" titulo="Claude Code"
      limitacion={mac ? 'Para ejecutar Claude con un perfil aislado, usa el token de configuración de ese perfil.' : undefined} /></section>
    <section aria-label="Antigravity"><CuentasCodex servicio={antigravity} proveedor="agy" titulo="Antigravity"
      limitacion="Los perfiles pueden compartir la sesión del CLI." /></section>
    <section aria-label="Gemini CLI">
      <h3>Gemini CLI</h3>
      {#await gemini}<p role="status">Consultando el CLI…</p>
      {:then agente}
        <p>{!agente?.instalado ? 'Gemini CLI no está instalado.' : agente.estado_sesion === 'sesion_activa' ? 'Sesión activa.' : agente.estado_sesion === 'sin_sesion' ? 'Sin sesión.' : 'No se pudo confirmar la sesión.'}</p>
        <button class="control-vista" disabled={!agente?.instalado || iniciando} onclick={iniciarGemini}>Iniciar sesión</button>
        <button class="control-vista" onclick={() => consulta++}>Actualizar estado</button>
      {:catch}<p role="status">No se pudo consultar Gemini CLI.</p><button class="control-vista" onclick={() => consulta++}>Reintentar</button>{/await}
      {#if aviso}<p role="status">{aviso}</p>{/if}
      {#if error}<p role="alert">No se pudo abrir Gemini CLI. Revisa la instalación e inténtalo otra vez.</p><DetalleTecnico texto={error} />{/if}
    </section>
  </div>
  <ApiKeys />
  <PanelCuotas />
</div>

<style>
  .sesiones { padding:10px 16px; }
  h2 { font-size:15px; }
  h3, p { font-size:13px; margin:0 0 6px; }
  section { padding-block:10px; border-top:1px solid var(--linea); }
</style>
