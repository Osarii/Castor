<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import FilaAjuste from './FilaAjuste.svelte';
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
  const gemini = $derived(consultarRegistro(consulta > 0).then(filas => filas.find(a => a.id === 'gemini')));
  let iniciando = $state(false), error = $state(''), aviso = $state('');
  type PermisoLlavero = { activo: boolean; fijado_por_entorno: boolean };
  let llave = $state<PermisoLlavero>();
  let consultaLlave = $state(0), guardandoLlave = $state(false), errorLlave = $state('');

  $effect(() => {
    if (!mac) return;
    void consultaLlave;
    let vigente = true;
    void invoke<PermisoLlavero>('llavero_antigravity').then(
      (valor) => { if (vigente) { llave = valor; errorLlave = ''; } },
      () => { if (vigente) errorLlave = 'No se pudo leer el permiso del llavero.'; },
    );
    return () => { vigente = false; };
  });

  async function cambiarLlave(evento: Event & { currentTarget: HTMLInputElement }) {
    const campo = evento.currentTarget;
    guardandoLlave = true;
    errorLlave = '';
    try {
      llave = await invoke<PermisoLlavero>('guardar_llavero_antigravity', { activo: campo.checked });
    } catch {
      campo.checked = llave?.activo === true;
      errorLlave = 'No se pudo guardar el permiso del llavero. Intenta cambiarlo de nuevo.';
    } finally { guardandoLlave = false; }
  }

  type AjusteRtk = { activo: boolean; disponible: boolean };
  let rtk = $state<AjusteRtk>();
  let guardandoRtk = $state(false), errorRtk = $state('');

  async function cargarRtk() {
    errorRtk = '';
    try { rtk = await invoke<AjusteRtk>('ajuste_rtk'); }
    catch { errorRtk = 'No se pudo leer el ajuste de RTK.'; }
  }

  $effect(() => { void cargarRtk(); });

  async function cambiarRtk(evento: Event & { currentTarget: HTMLInputElement }) {
    const campo = evento.currentTarget;
    guardandoRtk = true;
    errorRtk = '';
    try { rtk = await invoke<AjusteRtk>('guardar_ajuste_rtk', { activo: campo.checked }); }
    catch {
      campo.checked = rtk?.activo === true;
      errorRtk = 'No se pudo guardar el ajuste de RTK.';
    } finally { guardandoRtk = false; }
  }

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
    <section aria-label="Codex">
      <CuentasCodex>
        {#snippet avisosCuentas(cuentas)}
          {#each cuentas as cuenta (cuenta.id)}
            {#if cuenta.duplicada_de}
              <p role="status">"{cuenta.duplicada_de}" y "{cuenta.id}" son la misma cuenta de Codex. Iniciá sesión con otra cuenta en una de ellas.</p>
            {/if}
          {/each}
        {/snippet}
      </CuentasCodex>
      <FilaAjuste titulo="Limpiar salidas de comandos (RTK)"
        descripcion={rtk?.disponible === false ? 'Requiere el binario incluido con Quimera y el aislamiento de macOS.' : 'Reduce la salida de pruebas, compilación y Git en Codex.'}>
        {#snippet control(id, ayuda)}
          <input {id} type="checkbox" role="switch" aria-describedby={ayuda}
            checked={rtk?.activo ?? false} disabled={!rtk?.disponible || guardandoRtk}
            onchange={cambiarRtk} />
        {/snippet}
      </FilaAjuste>
      {#if errorRtk}
        <p role="alert">{errorRtk}</p>
        {#if !rtk}<button class="control-vista" onclick={cargarRtk}>Reintentar</button>{/if}
      {/if}
    </section>
    <section aria-label="Claude Code"><CuentasCodex servicio={claude} proveedor="claude" titulo="Claude Code" /></section>
    <section aria-label="Antigravity">
      <CuentasCodex servicio={antigravity} proveedor="agy" titulo="Antigravity"
        limitacion="Los perfiles pueden compartir la sesión del CLI." />
      {#if mac}
        <FilaAjuste titulo="Permitir que Antigravity lea su sesión del llavero"
          descripcion={llave?.fijado_por_entorno ? 'El permiso lo controla la variable ORCHESTOR_AGY_KEYCHAIN_CLI.' : undefined}>
          {#snippet control(id, ayuda)}
            <input {id} aria-describedby={ayuda} type="checkbox" role="switch"
              checked={llave?.activo ?? false} disabled={!llave || llave.fijado_por_entorno || guardandoLlave}
              onchange={cambiarLlave} />
          {/snippet}
        </FilaAjuste>
        {#if errorLlave}
          <p role="alert">{errorLlave}</p>
          {#if !llave}<button class="control-vista" onclick={() => consultaLlave++}>Reintentar</button>{/if}
        {/if}
      {/if}
    </section>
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
