<script lang="ts">
  import RegistroAgentes from './RegistroAgentes.svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import ComoFunciona from '$lib/ui/pagina/ComoFunciona.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import FilaAjuste from './FilaAjuste.svelte';
  import AjustePermisos from '$lib/modulos/permisos/AjustePermisos.svelte';
  import Accesibilidad from './Accesibilidad.svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';
  import PreferenciasUiNuevo from '$lib/ui/PreferenciasUiNuevo.svelte';
  let { categoria }: { categoria: 'apariencia' | 'agentes' } = $props();
  let cargando = $state(true);
  let errorLectura = $state('');
  let guardando = $state(false);
  let errorAjuste = $state('');
  let concurrencia = $state<number>();
  let chatNuevo = $state(true);
  async function cargar() {
    cargando = true;
    errorLectura = '';
    const [limite, ajusteChatNuevo] = await Promise.allSettled([
      invoke<number>('concurrencia_fases_global'),
      invoke<boolean>('ajuste_chat_nuevo'),
    ]);
    if (limite.status === 'fulfilled') concurrencia = limite.value;
    if (ajusteChatNuevo.status === 'fulfilled') chatNuevo = ajusteChatNuevo.value;
    if (limite.status === 'rejected' || ajusteChatNuevo.status === 'rejected') errorLectura = 'No se pudieron leer los ajustes de ejecución.';
    cargando = false;
  }
  onMount(() => { if (categoria === 'agentes') void cargar(); });
  async function cambiarConcurrencia(event: Event) {
    const maximo = Number((event.currentTarget as HTMLInputElement).value);
    if (!Number.isInteger(maximo) || maximo < 1 || maximo > 4) { errorAjuste = 'Usa un entero entre 1 y 4.'; return; }
    guardando = true;
    try { await invoke('guardar_concurrencia_fases_global', { maximo }); concurrencia = maximo; errorAjuste = ''; }
    catch (e) { errorAjuste = String(e); }
    finally { guardando = false; }
  }
  async function cambiarChatNuevo(event: Event) {
    const control = event.currentTarget as HTMLInputElement;
    const activo = control.checked;
    guardando = true;
    try { await invoke('guardar_ajuste_chat_nuevo', { activo }); chatNuevo = activo; errorAjuste = ''; }
    catch (e) { control.checked = chatNuevo; errorAjuste = String(e); }
    finally { guardando = false; }
  }
</script>

<section class="ajustes panel-aplicacion vista-escritorio" aria-label="Preferencias" aria-busy={guardando}>
  {#if categoria === 'apariencia'}
    <Accesibilidad />
    <PreferenciasUiNuevo />
  {:else}
    <RegistroAgentes />
    <Tarjeta><AjustePermisos /></Tarjeta>
    <Tarjeta>
      <FilaAjuste titulo="Fases simultáneas" descripcion="De 1 a 4 fases en ejecución al mismo tiempo.">
        {#snippet control(id, ayuda)}<input {id} aria-describedby={ayuda} type="number" min="1" max="4" step="1" value={concurrencia} disabled={cargando || guardando || !!errorLectura} onchange={cambiarConcurrencia} />{/snippet}
      </FilaAjuste>
      <FilaAjuste titulo="Abrir un chat nuevo cuando la conversación crece" descripcion="Codex puede continuar en otro chat al completar un paso del plan.">
        {#snippet control(id, ayuda)}<input {id} aria-describedby={ayuda} type="checkbox" role="switch" checked={chatNuevo} disabled={cargando || guardando || !!errorLectura} onchange={cambiarChatNuevo} />{/snippet}
      </FilaAjuste>
      {#if cargando}<CargaEscritorio mensaje="Leyendo la configuración de ejecución…" />{/if}
      {#if errorLectura}<p class="estado-escritorio" role="alert">{errorLectura} <button class="control-vista" onclick={cargar}>Reintentar</button></p>{/if}
      {#if errorAjuste}<p class="estado-escritorio" role="alert">No se pudo guardar el ajuste. {errorAjuste}</p>{/if}
    </Tarjeta>
    <ComoFunciona><p>El límite global se combina con el máximo de cada objetivo. Las cuentas se configuran por proveedor.</p></ComoFunciona>
  {/if}
</section>

<style>
  .ajustes { display:grid; gap:12px; height:auto; min-height:0; }
  .ajustes :global(.fila-ajuste + .fila-ajuste) { border-top:1px solid var(--linea); }
  .ajustes input[type="number"] { border:1px solid var(--linea2); border-radius:var(--r-control); background:var(--campo); color:var(--txt); padding:5px 7px; width:66px; }
  .ajustes input[type="checkbox"] { width:17px; height:17px; accent-color:var(--pri); }
</style>
