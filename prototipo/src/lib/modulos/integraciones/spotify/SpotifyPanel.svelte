<script lang="ts">
  import { onMount } from 'svelte';
  import BotonNuevo from '$lib/ui/botones/BotonNuevo.svelte';
  import { integraciones, mensajeSeguro } from '../comun/servicio';
  import { conectarOauth } from '../oauth-pkce';
  import { notificar } from '$lib/ui/notificaciones/estado.svelte';
  let { conectado = false, onCambio = () => {} }: { conectado?: boolean; onCambio?: () => void } = $props();
  let reproduccion = $state<Record<string, any> | null>(null), resultados = $state<Record<string, any>[]>([]), busqueda = $state('');
  let cargando = $state(false), error = $state(''), necesitaClientId = $state(false), clientId = $state('');
  onMount(() => { if (conectado) void actualizar(); });

  async function actualizar() {
    cargando = true; error = '';
    try { reproduccion = await integraciones.spotifyActual() as Record<string, any> | null; }
    catch (e) { error = mensajeSeguro(e, 'Spotify'); }
    finally { cargando = false; }
  }
  async function guardarClientId() {
    if (!clientId.trim() || cargando) return;
    cargando = true; error = '';
    try {
      await integraciones.oauthConfigurarClientId('spotify', clientId.trim());
      clientId = ''; necesitaClientId = false;
    } catch (e) { error = mensajeSeguro(e, 'Spotify'); }
    finally { cargando = false; }
    if (!error && !necesitaClientId) await conectar();
  }
  async function conectar() {
    cargando = true; error = '';
    try { await conectarOauth('spotify'); onCambio(); notificar('exito', 'Spotify quedó conectado.'); await actualizar(); }
    catch (e) {
      const texto = e instanceof Error ? e.message : String(e ?? '');
      if (texto.includes('QUIMERA_SPOTIFY_CLIENT_ID')) { necesitaClientId = true; error = ''; }
      else error = mensajeSeguro(e, 'Spotify');
    }
    finally { cargando = false; }
  }
  async function controlar(accion: string) {
    const texto = { play: 'reanudar la reproducción', pause: 'pausar la reproducción', next: 'saltar a la siguiente canción', previous: 'volver a la canción anterior' }[accion] ?? accion;
    if (!confirm(`¿${texto.charAt(0).toLocaleUpperCase('es') + texto.slice(1)} en Spotify?`)) return;
    cargando = true; error = '';
    try { await integraciones.spotifyControl(accion, true); await actualizar(); }
    catch (e) { error = mensajeSeguro(e, 'Spotify'); }
    finally { cargando = false; }
  }
  async function buscar() {
    if (!busqueda.trim()) return;
    cargando = true; error = '';
    try { const respuesta = await integraciones.spotifyBuscar(busqueda.trim()) as { tracks?: { items?: Record<string, any>[] } }; resultados = respuesta.tracks?.items ?? []; }
    catch (e) { error = mensajeSeguro(e, 'Spotify'); }
    finally { cargando = false; }
  }
</script>

<section class="proveedor" aria-label="Integración con Spotify">
  {#if !conectado}
    <p>Spotify abrirá el navegador del sistema para pedir permisos de reproducción y control.</p>
    <div class="acciones-conexion">
      <BotonNuevo variante="primario" cargando={cargando} onclick={conectar}>Conectar Spotify</BotonNuevo>
      <button type="button" class="enlace-config" onclick={() => { necesitaClientId = !necesitaClientId; error = ''; }} disabled={cargando}>
        {necesitaClientId ? 'Ocultar configuración' : 'Configurar o cambiar Client ID'}
      </button>
    </div>
    {#if necesitaClientId}
      <div class="configuracion">
        <strong>Configura la conexión de Spotify una vez</strong>
        <p>En <a href="https://developer.spotify.com/dashboard" target="_blank" rel="noreferrer">Spotify for Developers</a>, abre tu app y copia el valor de <strong>Client ID</strong> de sus ajustes, no el Client Secret. Si aparece <code>client_id: Invalid</code>, revisa que copiaste el ID de esa app. En “Redirect URIs” debe estar exactamente <code>http://127.0.0.1/spotify/callback</code>. Quimera guarda el ID en el llavero de este dispositivo.</p>
        <form onsubmit={e => { e.preventDefault(); void guardarClientId(); }}>
          <label>Client ID de Spotify<input bind:value={clientId} maxlength="128" autocomplete="off" spellcheck="false" /></label>
          <BotonNuevo type="submit" variante="primario" cargando={cargando} disabled={!clientId.trim()}>Guardar y conectar</BotonNuevo>
        </form>
      </div>
    {/if}
  {:else}
    <div class="cabecera"><strong>Spotify conectado</strong><BotonNuevo onclick={actualizar} disabled={cargando}>Actualizar</BotonNuevo></div>
    {#if reproduccion?.item}
      <article><strong>{reproduccion.item.name}</strong><span>{reproduccion.item.artists?.map((a: { name: string }) => a.name).join(', ')}</span><small>{reproduccion.is_playing ? 'En reproducción' : 'En pausa'}</small></article>
    {:else if !cargando}<p role="status">No hay ninguna canción en reproducción ahora.</p>{/if}
    <div class="controles"><BotonNuevo onclick={() => void controlar('previous')} disabled={cargando}>Anterior</BotonNuevo><BotonNuevo variante="primario" onclick={() => void controlar(reproduccion?.is_playing ? 'pause' : 'play')} disabled={cargando}>{reproduccion?.is_playing ? 'Pausar' : 'Reproducir'}</BotonNuevo><BotonNuevo onclick={() => void controlar('next')} disabled={cargando}>Siguiente</BotonNuevo></div>
    <form onsubmit={e => { e.preventDefault(); void buscar(); }}><label>Buscar música<input bind:value={busqueda} maxlength="200" /></label><BotonNuevo type="submit" cargando={cargando} disabled={!busqueda.trim()}>Buscar</BotonNuevo></form>
    {#if !cargando && busqueda && !resultados.length}<p role="status">No se encontraron canciones.</p>{/if}
    <div class="resultados">{#each resultados as track (track.id)}<article><strong>{track.name}</strong><span>{track.artists?.map((a: { name: string }) => a.name).join(', ')}</span></article>{/each}</div>
  {/if}
  {#if error}<p role="alert">{error}</p>{/if}
</section>

<style>
  .proveedor{display:grid;gap:12px}.proveedor p{margin:0;color:var(--txt2);font-size:var(--f-sec);line-height:1.5}.cabecera,.controles{display:flex;align-items:center;gap:8px;flex-wrap:wrap}.cabecera strong{margin-right:auto}.controles{justify-content:center}.acciones-conexion{display:flex;align-items:center;gap:12px;flex-wrap:wrap}.enlace-config{padding:6px 0;border:0;background:transparent;color:var(--txt2);font:inherit;font-size:var(--f-sec);text-decoration:underline;text-underline-offset:3px;cursor:pointer}.enlace-config:disabled{opacity:.55;cursor:default}article{display:grid;gap:4px;padding:11px;border:1px solid var(--linea);border-radius:9px;background:var(--panel-2)}article span,article small{color:var(--txt2);font-size:var(--f-sec)}form{display:flex;align-items:end;gap:8px}label{display:grid;gap:5px;flex:1;font-size:var(--f-sec)}input{min-width:0;padding:8px;border:1px solid var(--linea2);border-radius:8px;background:var(--campo);color:var(--txt);font:inherit}.configuracion{display:grid;gap:9px;padding:13px;border:1px solid var(--linea);border-radius:10px;background:var(--panel)}.configuracion>strong{font-size:.9rem}.configuracion a{color:var(--pri-t)}.configuracion code{overflow-wrap:anywhere}.resultados{display:grid;gap:6px}
</style>
