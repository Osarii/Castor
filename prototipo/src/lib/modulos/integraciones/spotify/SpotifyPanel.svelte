<script lang="ts">
  import { onMount } from 'svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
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
      <BotonPagina tamano="fila" ocupado={cargando} onclick={conectar}>Conectar Spotify</BotonPagina>
      <button type="button" class="enlace-config" onclick={() => { necesitaClientId = !necesitaClientId; error = ''; }} disabled={cargando}>
        {necesitaClientId ? 'Ocultar configuración' : 'Configurar o cambiar Client ID'}
      </button>
    </div>
    {#if necesitaClientId}
      <div class="configuracion">
        <strong>Configurá la conexión de Spotify una vez</strong>
        <p>En <a href="https://developer.spotify.com/dashboard" target="_blank" rel="noreferrer">Spotify for Developers</a>, abrí tu app y copiá el valor de <strong>Client ID</strong> de sus ajustes, no el Client Secret. Si aparece <code>client_id: Invalid</code>, revisá que copiaste el ID de esa app. En “Redirect URIs” debe estar exactamente <code>http://127.0.0.1/spotify/callback</code>. Quimera guarda el ID en el llavero de este dispositivo.</p>
        <form onsubmit={e => { e.preventDefault(); void guardarClientId(); }}>
          <label>Client ID de Spotify<input bind:value={clientId} maxlength="128" autocomplete="off" spellcheck="false" /></label>
          <BotonPagina tamano="fila" type="submit"  ocupado={cargando} disabled={!clientId.trim()}>Guardar y conectar</BotonPagina>
        </form>
      </div>
    {/if}
  {:else}
    <div class="cabecera"><BotonPagina tamano="fila" variante="suave" onclick={actualizar} disabled={cargando}>Actualizar</BotonPagina></div>
    {#if reproduccion?.item}
      <article><strong>{reproduccion.item.name}</strong><span>{reproduccion.item.artists?.map((a: { name: string }) => a.name).join(', ')}</span><small>{reproduccion.is_playing ? 'En reproducción' : 'En pausa'}</small></article>
    {:else if !cargando}<p role="status">No hay ninguna canción en reproducción ahora.</p>{/if}
    <div class="controles"><BotonPagina tamano="fila" variante="suave" onclick={() => void controlar('previous')} disabled={cargando}>Anterior</BotonPagina><BotonPagina tamano="fila" onclick={() => void controlar(reproduccion?.is_playing ? 'pause' : 'play')} disabled={cargando}>{reproduccion?.is_playing ? 'Pausar' : 'Reproducir'}</BotonPagina><BotonPagina tamano="fila" variante="suave" onclick={() => void controlar('next')} disabled={cargando}>Siguiente</BotonPagina></div>
    <form onsubmit={e => { e.preventDefault(); void buscar(); }}><label>Buscar música<input bind:value={busqueda} maxlength="200" /></label><BotonPagina tamano="fila" type="submit" ocupado={cargando} disabled={!busqueda.trim()}>Buscar</BotonPagina></form>
    {#if !cargando && busqueda && !resultados.length}<p role="status">No se encontraron canciones.</p>{/if}
    <div class="resultados">{#each resultados as track (track.id)}<article><strong>{track.name}</strong><span>{track.artists?.map((a: { name: string }) => a.name).join(', ')}</span></article>{/each}</div>
  {/if}
  {#if error}<p role="alert">{error} {conectado ? 'Revisá la conexión y volvé a intentar.' : 'Volvé a intentar la conexión.'}</p>{/if}
</section>

<style>
  .proveedor, form, label, article, .resultados, .configuracion { display:grid; gap:8px; min-width:0; }
  .proveedor { gap:14px; justify-items:start; }
  form, .resultados { width:100%; }
  form { justify-items:start; }
  label { width:100%; color:var(--txt2); }
  input { box-sizing:border-box; width:100%; padding:8px 10px; border:0; border-radius:8px; background:var(--hoy-suave); color:var(--txt); font:inherit; }
  input:focus-visible, .enlace-config:focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:2px; }
  p, span, small { color:var(--txt2); margin:0; font-size:14px; }
  code { font-size:13px; }
  article { gap:3px; }
  .controles, .acciones-conexion { display:flex; gap:6px; flex-wrap:wrap; }
  .enlace-config { min-height:34px; padding:6px 10px; border-radius:17px; font:600 14px var(--sans); color:var(--txt2); }
  .enlace-config:hover { background:var(--hoy-suave); }
  [role='alert'] { color:var(--hoy-rojo-texto); }
</style>
