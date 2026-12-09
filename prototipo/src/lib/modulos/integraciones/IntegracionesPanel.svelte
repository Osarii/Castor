<script lang="ts">
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import TarjetaMetrica from '$lib/ui/pagina/TarjetaMetrica.svelte';
  import ComoFunciona from '$lib/ui/pagina/ComoFunciona.svelte';
  import { onMount } from 'svelte';
  import FilaAjuste from '$lib/modulos/ajustes/FilaAjuste.svelte';
  import BotonNuevo from '$lib/ui/botones/BotonNuevo.svelte';
  import CentroNotificaciones from '$lib/ui/notificaciones/CentroNotificaciones.svelte';
  import TrelloPanel from './trello/TrelloPanel.svelte';
  import GmailPanel from './gmail/GmailPanel.svelte';
  import SpotifyPanel from './spotify/SpotifyPanel.svelte';
  import { integraciones, mensajeSeguro } from './comun/servicio';
  import type { EstadoIntegracion, Proveedor } from './comun/tipos';
  import { notificar } from '$lib/ui/notificaciones/estado.svelte';
  import { enTauri as esEntornoTauri } from '$lib/util/tauri';
  const enTauri = esEntornoTauri();
  let estados = $state<EstadoIntegracion[]>([]);
  let activo = $state<Proveedor>('gmail');
  let cargando = $state(false), error = $state('');
  const proveedores = [{ id: 'trello', nombre: 'Trello' }, { id: 'gmail', nombre: 'Gmail' }, { id: 'spotify', nombre: 'Spotify' }] as const;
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

<div class="integraciones" aria-busy={cargando}>
  <div class="metricas-integraciones">
    {#each proveedores as { id, nombre } (id)}
      <TarjetaMetrica etiqueta={nombre} valor={estados.some(estado => estado.proveedor === id) ? (conectado(id) ? 'Conectado' : 'Sin conectar') : null} />
    {/each}
  </div>
  <Tarjeta titulo="Servicios externos">
    <FilaAjuste titulo="Servicio de integración">
      {#snippet control(id)}
        <select {id} class="control-vista" bind:value={activo}>
          {#each proveedores as proveedor (proveedor.id)}
            <option value={proveedor.id}>{proveedor.nombre}{conectado(proveedor.id) ? ' · Conectado' : ''}</option>
          {/each}
        </select>
      {/snippet}
    </FilaAjuste>
    <FilaAjuste titulo="Estado de las conexiones">
      {#snippet control(id)}<button {id} type="button" class="control-vista" onclick={actualizar} disabled={cargando}>Actualizar estado</button>{/snippet}
    </FilaAjuste>
    {#if cargando && !estados.length}<p role="status">Cargando estado de las integraciones…</p>{/if}
    {#if error}<p role="alert">{error}</p>{/if}
  </Tarjeta>
  <Tarjeta titulo={proveedores.find(proveedor => proveedor.id === activo)?.nombre}>
    {#if activo === 'trello'}<TrelloPanel conectado={conectado('trello')} onCambio={actualizar} />
    {:else if activo === 'gmail'}<GmailPanel conectado={conectado('gmail')} onCambio={actualizar} />
    {:else}<SpotifyPanel conectado={conectado('spotify')} onCambio={actualizar} />{/if}
    {#if conectado(activo)}<BotonNuevo variante="peligro" onclick={() => void desconectar(activo)} disabled={cargando}>Desconectar {activo}</BotonNuevo>{/if}
  </Tarjeta>
  <ComoFunciona><p>Las credenciales se conservan en el llavero del sistema. Las operaciones que modifican datos piden confirmación.</p></ComoFunciona>
  <CentroNotificaciones />
</div>

<style>
  .integraciones { position:relative; display:grid; gap:14px; }
  .metricas-integraciones { display:grid; gap:12px; grid-template-columns:repeat(auto-fit,minmax(min(100%, 155px),1fr)); }
  p { margin:0; font-size:var(--f-sec); }
  [role="alert"] { color:var(--rojo); }
</style>
