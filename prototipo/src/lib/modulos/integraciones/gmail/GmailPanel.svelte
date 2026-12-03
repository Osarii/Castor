<script lang="ts">
  import { onMount } from 'svelte';
  import BotonNuevo from '$lib/ui/botones/BotonNuevo.svelte';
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
    <BotonNuevo variante="primario" cargando={cargando} onclick={conectar}>Conectar Gmail</BotonNuevo>
  {:else}
    <div class="cabecera"><strong>Gmail conectado</strong><BotonNuevo onclick={cargar} disabled={cargando}>Actualizar mensajes</BotonNuevo></div>
    <form onsubmit={e => { e.preventDefault(); void enviar(); }}>
      <h3>Redactar</h3><label>Para<input type="email" autocomplete="off" bind:value={para} required /></label>
      <label>Asunto<input bind:value={asunto} maxlength="998" /></label><label>Mensaje<textarea bind:value={texto} rows="4" maxlength="200000"></textarea></label>
      <BotonNuevo type="submit" variante="primario" cargando={cargando} disabled={!para.trim()}>Enviar correo</BotonNuevo>
    </form>
    <h3>Mensajes recientes</h3>
    {#if cargando}<p role="status">Cargando mensajes…</p>{:else if !mensajes.length}<p role="status">No hay mensajes recientes en la bandeja de entrada.</p>{/if}
    <div class="mensajes">{#each mensajes as mensaje (mensaje.id)}<button class="mensaje" aria-current={detalle?.id === mensaje.id ? 'true' : undefined} onclick={() => void leer(mensaje.id)}><strong>{encabezado(mensaje, 'Subject') || '(sin asunto)'}</strong><span>{encabezado(mensaje, 'From')}</span><small>{mensaje.snippet}</small></button>{/each}</div>
    {#if detalle}<article><div class="cabecera"><h3>{detalle.asunto || '(sin asunto)'}</h3><BotonNuevo variante="fantasma" ariaLabel="Cerrar mensaje" onclick={() => detalle = null}>Cerrar</BotonNuevo></div><p>De: {detalle.de}</p><p>{detalle.fecha}</p><pre>{detalle.texto}</pre></article>{/if}
  {/if}
  {#if error}<p role="alert">{error}</p>{/if}
</section>

<style>
  .proveedor{display:grid;gap:12px}.proveedor p{margin:0;color:var(--txt2);font-size:var(--f-sec);line-height:1.5}.proveedor h3{margin:0;font-size:.9rem}.cabecera{display:flex;align-items:center;gap:8px}.cabecera strong{margin-right:auto}
  form{display:grid;gap:8px;padding:12px;border:1px solid var(--linea);border-radius:10px}label{display:grid;gap:5px;font-size:var(--f-sec)}input,textarea{min-width:0;padding:8px;border:1px solid var(--linea2);border-radius:8px;background:var(--campo);color:var(--txt);font:inherit}textarea{resize:vertical}
  .mensajes{display:grid;gap:6px}.mensaje{display:grid;gap:3px;text-align:left;padding:10px;border:1px solid var(--linea);border-radius:8px;background:var(--panel-2);color:var(--txt)}.mensaje:hover{border-color:var(--focus-line)}.mensaje span,.mensaje small{overflow:hidden;text-overflow:ellipsis;white-space:nowrap;color:var(--txt2)}article{display:grid;gap:8px;padding:12px;border:1px solid var(--linea2);border-radius:10px;background:var(--panel-2)}article pre{margin:0;max-height:240px;overflow:auto;white-space:pre-wrap;overflow-wrap:anywhere;font:inherit}
</style>
