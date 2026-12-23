<script lang="ts">
  import { onMount } from 'svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import { integraciones, mensajeSeguro } from '../comun/servicio';
  import { conectarOauth } from '../oauth-pkce';
  import type { DetalleGmail, MensajeGmail } from '../comun/tipos';
  import { notificar } from '$lib/ui/notificaciones/estado.svelte';
  let { conectado = false, onCambio = () => {} }: { conectado?: boolean; onCambio?: () => void } = $props();
  let mensajes = $state<MensajeGmail[]>([]), detalle = $state<DetalleGmail | null>(null);
  let para = $state(''), asunto = $state(''), texto = $state(''), cargando = $state(false), error = $state('');
  onMount(() => { if (conectado) void cargar(); });

  async function cargar() {
    cargando = true; error = '';
    try { mensajes = await integraciones.gmailListar() as MensajeGmail[]; }
    catch (e) { error = mensajeSeguro(e, 'Gmail'); }
    finally { cargando = false; }
  }
  async function conectar() {
    cargando = true; error = '';
    try { await conectarOauth('gmail'); onCambio(); notificar('exito', 'Gmail quedó conectado.'); await cargar(); }
    catch (e) { error = mensajeSeguro(e, 'Gmail'); }
    finally { cargando = false; }
  }
  async function leer(id: string) {
    cargando = true; error = '';
    try { detalle = await integraciones.gmailLeer(id) as DetalleGmail; }
    catch (e) { error = mensajeSeguro(e, 'Gmail'); }
    finally { cargando = false; }
  }
  async function enviar() {
    if (!para.trim() || !confirm(`¿Enviar el mensaje «${asunto || '(sin asunto)'}» a ${para.trim()}?`)) return;
    cargando = true; error = '';
    try { await integraciones.gmailEnviar(para.trim(), asunto, texto, true); para = ''; asunto = ''; texto = ''; notificar('exito', 'Correo enviado.'); }
    catch (e) { error = mensajeSeguro(e, 'Gmail'); }
    finally { cargando = false; }
  }

  function encabezado(m: MensajeGmail, nombre: string) { return m.headers?.find(h => h.name.toLowerCase() === nombre.toLowerCase())?.value ?? ''; }
</script>

<section class="proveedor" aria-label="Integración con Gmail">
  {#if !conectado}
    <p>Google abrirá el navegador del sistema para solicitar acceso a mensajes recientes y envío de correo.</p>
    <BotonPagina tamano="fila" ocupado={cargando} onclick={conectar}>Conectar Gmail</BotonPagina>
  {:else}
    <div class="cabecera">
      <h3>Mensajes recientes</h3>
      <BotonPagina tamano="fila" variante="discreto" onclick={cargar} disabled={cargando}>Actualizar mensajes</BotonPagina>
    </div>
    {#if cargando}<p role="status">Cargando mensajes…</p>{:else if !mensajes.length}<p role="status">No hay mensajes recientes en la bandeja de entrada.</p>{/if}
    <div class="mensajes" role="group" aria-label="Mensajes recientes" use:navegarFilas>{#each mensajes as mensaje (mensaje.id)}<button class="mensaje" data-fila aria-current={detalle?.id === mensaje.id ? 'true' : undefined} onclick={() => void leer(mensaje.id)}><strong>{encabezado(mensaje, 'Subject') || '(sin asunto)'}</strong><span>{encabezado(mensaje, 'From')}</span><small>{mensaje.snippet}</small></button>{/each}</div>
    {#if detalle}<article><div class="cabecera"><h3>{detalle.asunto || '(sin asunto)'}</h3><BotonPagina tamano="fila" variante="discreto" aria-label="Cerrar mensaje" onclick={() => detalle = null}>Cerrar</BotonPagina></div><p>De: {detalle.de}</p><p>{detalle.fecha}</p><pre>{detalle.texto}</pre></article>{/if}
    <form onsubmit={e => { e.preventDefault(); void enviar(); }}>
      <h3>Redactar</h3><label>Para<input type="email" autocomplete="off" bind:value={para} required /></label>
      <label>Asunto<input bind:value={asunto} maxlength="998" /></label><label>Mensaje<textarea bind:value={texto} rows="4" maxlength="200000"></textarea></label>
      <BotonPagina tamano="fila" type="submit" ocupado={cargando} disabled={!para.trim()}>Enviar correo</BotonPagina>
    </form>
  {/if}
  {#if error}<p role="alert">{error} {conectado ? 'Revisá la conexión y volvé a intentar.' : 'Volvé a intentar la conexión.'}</p>{/if}
</section>

<style>
  .proveedor, form, label, article { display:grid; gap:9px; min-width:0; }
  .proveedor { gap:14px; justify-items:start; }
  form, .mensajes, article { width:100%; }
  form { justify-items:start; }
  label { width:100%; color:var(--txt2); }
  h3 { margin:0; font:700 21px/1.15 var(--titulo); }
  p, small, .mensaje span { margin:0; color:var(--txt2); font-size:14px; }
  input, textarea { box-sizing:border-box; width:100%; padding:8px 10px; border:0; border-radius:8px; background:var(--hoy-suave); color:var(--txt); font:inherit; }
  input:focus-visible, textarea:focus-visible, .mensaje:focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:2px; }
  textarea { resize:vertical; }
  .cabecera { display:flex; width:100%; align-items:center; justify-content:space-between; flex-wrap:wrap; gap:6px; }
  .mensajes { display:grid; gap:5px; }
  .mensaje { display:grid; gap:3px; text-align:start; padding:7px 8px; border-radius:9px; overflow-wrap:anywhere; }
  .mensaje:hover, .mensaje[aria-current='true'] { background:var(--hoy-suave); }
  pre { margin:0; white-space:pre-wrap; overflow-wrap:anywhere; font:inherit; user-select:text; }
  [role='alert'] { color:var(--hoy-rojo-texto); }
</style>
