<script lang="ts">
  import { seccionesResumen, textoCierre } from './recorridoModelo';
  import type { ControlCierre } from './usarCierre.svelte';

  /** `enFoco`: el foco de la Portada ya dice cómo va el cierre y ofrece su acción principal. */
  let { id, cierre, enFoco }: { id: string; cierre: ControlCierre; enFoco: boolean } = $props();
  const titulo = $props.id();
  const datos = $derived(cierre.datos);
  const secciones = $derived(seccionesResumen(datos?.resumen ?? ''));
</script>

{#if cierre.terminado || !enFoco || cierre.aviso}
  <section class="cierre" aria-labelledby={titulo}>
    <header>
      <h3 id={titulo}>{cierre.terminado ? 'Qué se hizo' : 'Verificación final'}</h3>
      {#if cierre.terminado}
        {#if !enFoco}<button type="button" onclick={cierre.abrirVisor}>Ver recorrido</button>{/if}
        {#if datos?.web && !datos.humo_superado}
          <button type="button" disabled={cierre.ocupado} onclick={() => cierre.actuar('rehacer')}>Verificar aplicación completa</button>
        {/if}
        <button type="button" disabled={cierre.ocupado} onclick={() => cierre.actuar('copiar')}>Copiar resumen</button>
        <button type="button" disabled={cierre.ocupado} onclick={() => cierre.actuar('guardar')}>Guardar como…</button>
      {:else if !enFoco && datos?.estado === 'fallido'}
        <button type="button" disabled={cierre.ocupado} onclick={() => cierre.actuar('rehacer')}>Volver a verificar</button>
      {/if}
    </header>
    {#if cierre.terminado}
      {#each secciones as seccion}
        <h4>{seccion.titulo}</h4>
        <p>{seccion.cuerpo}</p>
      {:else}<p>{datos?.resumen || 'El cierre no dejó un resumen escrito.'}</p>{/each}
    {:else if !enFoco}
      <p role="status">{cierre.errorLectura || textoCierre(datos)}</p>
      {#if datos?.error}<p>{datos.error}</p>{/if}
    {/if}
    {#if cierre.aviso && !cierre.visor}<p role="status">{cierre.aviso}</p>{/if}
  </section>
{/if}

{#if cierre.visor && datos}
  {#await import('./VisorRecorrido.svelte') then modulo}
    <modulo.default {id} pasos={datos.pasos} ocupado={cierre.ocupado} aviso={cierre.aviso}
      abrirWeb={datos.web ? () => void cierre.abrirIntegrado() : undefined}
      abrirPaso={datos.web ? paso => void cierre.abrirIntegrado(paso) : undefined}
      abrirSistema={datos.web ? paso => void cierre.actuar('abrir_web', paso) : undefined}
      cerrar={cierre.cerrarVisor} />
  {/await}
{/if}

<style>
  header { display:flex; flex-wrap:wrap; align-items:baseline; gap:4px 18px; margin-bottom:6px; }
  h3 { flex:1; margin:0; color:var(--hoy-titulo); font-size:23px; font-weight:700; }
  header button { color:var(--txt2); font-size:14px; font-weight:600; }
  header button:hover:not(:disabled) { color:var(--hoy-titulo); }
  header button:focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:3px; border-radius:4px; }
  header button:disabled { opacity:.6; }
  h4 { margin:12px 0 2px; color:var(--hoy-titulo); font-family:var(--sans); font-size:16px; font-weight:600; letter-spacing:0; }
  p { max-width:66ch; margin:0; color:var(--txt2); font-size:15px; line-height:1.5; white-space:pre-wrap; overflow-wrap:anywhere; user-select:text; }
</style>
