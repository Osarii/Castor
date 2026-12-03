<script lang="ts">
  import { onMount } from 'svelte';
  import BotonNuevo from '$lib/ui/botones/BotonNuevo.svelte';
  import CentroNotificaciones from '$lib/ui/notificaciones/CentroNotificaciones.svelte';
  import TrelloPanel from './trello/TrelloPanel.svelte';
  import GmailPanel from './gmail/GmailPanel.svelte';
  import SpotifyPanel from './spotify/SpotifyPanel.svelte';
  import { integraciones, mensajeSeguro } from './comun/servicio';
  import type { EstadoIntegracion, Proveedor } from './comun/tipos';
  import { notificar } from '$lib/ui/notificaciones/estado.svelte';
  let estados = $state<EstadoIntegracion[]>([]);
  let activo = $state<Proveedor>('trello');
  let cargando = $state(false), error = $state('');
  const conectado = (proveedor: Proveedor) => estados.find(e => e.proveedor === proveedor)?.conectado ?? false;
  onMount(() => void actualizar());

  async function actualizar() {
    cargando = true; error = '';
    try { estados = await integraciones.estado(); }
    catch (e) { error = mensajeSeguro(e, 'integraciones'); }
    finally { cargando = false; }
  }
  async function desconectar(proveedor: Proveedor) {
    if (!confirm(`¿Desconectar ${proveedor}? El acceso guardado se quitará del llavero de este dispositivo.`)) return;
    cargando = true; error = '';
    try { await integraciones.desconectar(proveedor); await actualizar(); notificar('informacion', `${proveedor} quedó desconectado.`); }
    catch (e) { error = mensajeSeguro(e, proveedor); }
    finally { cargando = false; }
  }
</script>

<section class="integraciones" aria-label="Integraciones">
  <p>Conecta servicios externos. Las credenciales se conservan en el llavero del sistema; las operaciones que modifican datos piden confirmación.</p>
  <div class="barra"><div class="proveedores" role="group" aria-label="Servicio de integración">
    {#each [['trello','Trello'],['gmail','Gmail'],['spotify','Spotify']] as item}
      <button type="button" aria-pressed={activo === item[0]} onclick={() => activo = item[0] as Proveedor}>{item[1]}{#if conectado(item[0] as Proveedor)}<span aria-label="Conectado"> · Conectado</span>{/if}</button>
    {/each}
  </div>
  <BotonNuevo onclick={actualizar} disabled={cargando}>Actualizar estado</BotonNuevo></div>
  {#if cargando && !estados.length}<p role="status">Cargando estado de las integraciones…</p>{/if}
  {#if error}<p role="alert">{error}</p>{/if}
  {#if activo === 'trello'}<TrelloPanel conectado={conectado('trello')} onCambio={actualizar} />
  {:else if activo === 'gmail'}<GmailPanel conectado={conectado('gmail')} onCambio={actualizar} />
  {:else}<SpotifyPanel conectado={conectado('spotify')} onCambio={actualizar} />{/if}
  {#if conectado(activo)}<BotonNuevo variante="peligro" onclick={() => void desconectar(activo)} disabled={cargando}>Desconectar {activo}</BotonNuevo>{/if}
  <CentroNotificaciones />
</section>

<style>
  .integraciones{position:relative;display:grid;gap:12px}.integraciones>p{margin:0;color:var(--txt2);font-size:var(--f-sec);line-height:1.5}.barra{display:flex;align-items:center;justify-content:space-between;flex-wrap:wrap;gap:8px}.proveedores{display:flex;gap:5px;flex-wrap:wrap}.proveedores button{min-height:38px;padding:7px 10px;border:1px solid transparent;border-radius:8px;color:var(--txt2)}.proveedores button[aria-pressed='true']{background:var(--panel-2);border-color:var(--linea2);color:var(--txt)}.proveedores button:focus-visible{outline:2px solid var(--focus-line);outline-offset:2px}.proveedores span{font-size:.7em;color:var(--ok)}
</style>
