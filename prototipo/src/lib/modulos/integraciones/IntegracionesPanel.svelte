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
  import { enTauri as esEntornoTauri } from '$lib/util/tauri';
  const enTauri = esEntornoTauri();
  let estados = $state<EstadoIntegracion[]>([]);
  let activo = $state<Proveedor>('gmail');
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

<section class="integraciones" aria-label="Conexiones para construir con Quimera">
  <header>
    <div><p class="kicker">CONEXIONES</p><h2>Conecta tus herramientas</h2>
      <p>Vincula servicios que Quimera ya puede usar. Verás qué permisos y acciones ofrece cada conexión antes de autorizarla.</p>
    </div>
    <BotonNuevo onclick={actualizar} disabled={cargando}>Actualizar</BotonNuevo>
  </header>
  <div class="proveedores" role="group" aria-label="Elige un servicio">
    {#each [
      { id: 'gmail', nombre: 'Gmail', letra: 'G', ayuda: 'Consulta y redacta correos' },
      { id: 'trello', nombre: 'Trello', letra: 'T', ayuda: 'Organiza tableros y tarjetas' },
      { id: 'spotify', nombre: 'Spotify', letra: 'S', ayuda: 'Busca y controla música' },
    ] as item}
      <button class="servicio" type="button" aria-pressed={activo === item.id} onclick={() => activo = item.id as Proveedor}>
        <span class="marca" aria-hidden="true">{item.letra}</span>
        <span class="datos"><span class="nombre">{item.nombre}</span><span class="ayuda">{item.ayuda}</span></span>
        <span class="estado" class:conectado={conectado(item.id as Proveedor)}>
          <i></i>{conectado(item.id as Proveedor) ? 'Conectado' : 'Conectar'}
        </span>
      </button>
    {/each}
  </div>
  {#if cargando && !estados.length}<p role="status">Consultando conexiones…</p>{/if}
  {#if !enTauri}<p class="nota">Las conexiones están disponibles en la aplicación de escritorio de Quimera.</p>{/if}
  {#if error}<p role="alert">{error}</p>{/if}
  <div class="detalle">
  {#if activo === 'trello'}<TrelloPanel conectado={conectado('trello')} onCambio={actualizar} />
  {:else if activo === 'gmail'}<GmailPanel conectado={conectado('gmail')} onCambio={actualizar} />
  {:else}<SpotifyPanel conectado={conectado('spotify')} onCambio={actualizar} />{/if}
  {#if conectado(activo)}<BotonNuevo variante="peligro" onclick={() => void desconectar(activo)} disabled={cargando}>Desconectar {activo}</BotonNuevo>{/if}
  </div>
  <CentroNotificaciones />
</section>

<style>
  .integraciones{position:relative;display:grid;gap:14px;max-width:920px}.integraciones header{display:flex;align-items:start;justify-content:space-between;gap:16px}.integraciones header>div{display:grid;gap:5px;max-width:650px}.integraciones h2,.integraciones p{margin:0}.integraciones h2{font-size:1.2rem;letter-spacing:-.02em}.integraciones header p:not(.kicker){color:var(--txt2);font-size:var(--f-sec);line-height:1.5}.kicker{color:var(--pri-t);font-size:.7rem;font-weight:700;letter-spacing:.12em}.proveedores{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,245px),1fr));gap:9px}.servicio{display:grid;grid-template-columns:38px minmax(0,1fr);grid-template-rows:auto auto;align-items:center;gap:0 11px;min-height:76px;padding:11px;text-align:left;border:1px solid var(--linea);border-radius:12px;background:var(--panel);color:var(--txt);transition:border-color .15s,background .15s}.servicio:hover{border-color:var(--linea2);background:var(--panel-2)}.servicio[aria-pressed='true']{border-color:color-mix(in srgb,var(--pri) 55%,var(--linea));box-shadow:inset 0 0 0 1px color-mix(in srgb,var(--pri) 25%,transparent)}.servicio:focus-visible{outline:2px solid var(--focus-line);outline-offset:2px}.marca{grid-row:1/3;display:grid;place-items:center;width:38px;height:38px;border-radius:10px;background:var(--panel-2);font-size:1rem;font-weight:750}.datos{display:grid;gap:2px;min-width:0}.nombre{font-weight:650}.ayuda{color:var(--txt2);font-size:.76rem}.estado{grid-column:2;display:flex;align-items:center;gap:6px;margin-top:6px;color:var(--txt3);font-size:.7rem}.estado i{width:7px;height:7px;border-radius:50%;background:var(--txt3)}.estado.conectado{color:var(--ok)}.estado.conectado i{background:var(--ok)}.detalle{display:grid;gap:12px;min-width:0;padding:14px;border:1px solid var(--linea);border-radius:12px;background:var(--panel)}.nota{margin:0;color:var(--txt2);font-size:var(--f-sec)}
  @media(max-width:520px){.integraciones header{display:grid}.integraciones header>button{justify-self:start}.detalle{padding:10px}}
</style>
