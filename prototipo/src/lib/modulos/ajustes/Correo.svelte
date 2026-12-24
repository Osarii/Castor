<script lang="ts">
  import { authFde, cambiarCorreoEscritorio, cerrarSesionEscritorio, actualizarCorreoEscritorio, reenviarCorreoEscritorio } from '$lib/estado/authEscritorio.svelte';
  import { estadoCorreo } from '$lib/estado/correo';
  let { alSalir = cerrarSesionEscritorio }: { alSalir?: () => Promise<void> } = $props();
  const ocupado = $derived(authFde.guardandoCorreo || authFde.actualizandoCorreo);
  const id = $props.id();
  let correo = $state('');
</script>

<section aria-labelledby={`${id}-cuenta`}>
  <h2 id={`${id}-cuenta`}>Cuenta</h2>
  {#if authFde.cargando}
    <p role="status">Cargando la sesión…</p>
  {:else if !authFde.usuario}
    <p role="status">Sin sesión iniciada.</p>
  {:else}
    <p><strong>{authFde.usuario.nombre}</strong></p>
  {/if}
  <p>Usuario de GitHub: {authFde.usuario?.github ? `@${authFde.usuario.github}` : 'No disponible en esta sesión'}</p>
  {#if authFde.usuario?.github}<p>El acceso a tu cuenta sigue siendo con GitHub.</p>{/if}
  <h3>Correo electrónico</h3>
  {#if authFde.usuario}<p>{estadoCorreo(authFde.usuario)}</p>{/if}
  <p>Correo actual: {authFde.usuario?.correo || 'Sin correo vinculado'}</p>
  {#if authFde.usuario?.correoPendiente}
    <p role="status">Por confirmar: <strong>{authFde.usuario.correoPendiente}</strong>. El correo actual se conserva hasta completar el cambio.</p>
    <button type="button" class="b" disabled={ocupado} onclick={() => void reenviarCorreoEscritorio()}>Reenviar confirmación</button>
  {/if}
  <button type="button" class="b" disabled={ocupado} onclick={() => void actualizarCorreoEscritorio()}>{authFde.actualizandoCorreo ? 'Actualizando…' : 'Actualizar estado'}</button>
  <form onsubmit={(e) => { e.preventDefault(); void cambiarCorreoEscritorio(correo); }}>
    <label for={`${id}-correo`}>Añadir o cambiar el correo</label>
    <input id={`${id}-correo`} type="email" autocomplete="email" required aria-describedby={`${id}-ayuda`} bind:value={correo} disabled={ocupado} />
    <p id={`${id}-ayuda`}>Te llegará un correo de confirmación. Si ya tienes uno, puede ser necesario confirmar el cambio en ambas direcciones.</p>
    <p>El enlace confirma el correo antes de abrir la página final. Si esa página no carga o el navegador muestra un error, vuelve a Quimera y pulsa «Actualizar estado» para comprobarlo. Un enlace vencido o inválido no confirma el cambio.</p>
    <button type="submit" class="b" disabled={ocupado}>{authFde.guardandoCorreo ? 'Enviando…' : 'Solicitar cambio de correo'}</button>
  </form>
  {#if authFde.errorCorreo}<p class="error" role="alert">{authFde.errorCorreo}</p>{/if}
  {#if authFde.mensajeCorreo}<p role="status">{authFde.mensajeCorreo}</p>{/if}
  <button type="button" class="b fantasma" disabled={ocupado || authFde.cerrandoSesion} onclick={() => void alSalir()}>{authFde.cerrandoSesion ? 'Cerrando sesión…' : 'Cerrar sesión'}</button>
  {#if authFde.error}<p class="error" role="alert">{authFde.error}</p>{/if}
</section>

<style>
  section { padding:10px; background:var(--panel-2); border:1px solid var(--linea); border-radius:var(--r-panel); }
  h3 { margin:12px 0 5px; font-size:1rem; }
  button { min-height:32px; margin:4px 4px 4px 0; }
  h2 { margin:0 0 6px; font-size:1rem; }
  form { display:grid; gap:6px; margin:10px 0; }
  label { font-size:var(--f-sec); }
  input { width:100%; min-width:0; padding:6px 8px; border:1px solid var(--linea2); border-radius:var(--r-control); background:var(--campo); color:var(--txt); }
  p { color:var(--txt2); line-height:1.6; font-size:var(--f-sec); overflow-wrap:anywhere; }
  .error { color:var(--rojo); }
  @media(pointer:coarse) { button { min-height:44px; } }
</style>
