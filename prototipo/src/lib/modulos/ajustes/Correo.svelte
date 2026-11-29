<script lang="ts">
  import { authFde, cambiarCorreoEscritorio, cerrarSesionEscritorio } from '$lib/estado/authEscritorio.svelte';
  let correo = $state('');
</script>

<section aria-labelledby="ajuste-correo">
  <h2 id="ajuste-correo">Correo</h2>
  <p>Correo actual: {authFde.usuario?.correo || 'Sin correo vinculado'}</p>
  <form onsubmit={(e) => { e.preventDefault(); void cambiarCorreoEscritorio(correo); }}>
    <label for="nuevo-correo">Añadir o cambiar el correo</label>
    <input id="nuevo-correo" type="email" autocomplete="email" required bind:value={correo} disabled={authFde.guardandoCorreo} />
    <p>Te llegará un correo de confirmación. Si ya tenés uno, puede ser necesario confirmar el cambio en ambas direcciones.</p>
    <button type="submit" class="b" disabled={authFde.guardandoCorreo}>{authFde.guardandoCorreo ? 'Enviando…' : 'Solicitar cambio de correo'}</button>
  </form>
  {#if authFde.errorCorreo}<p class="error" role="alert">{authFde.errorCorreo}</p>{/if}
  {#if authFde.mensajeCorreo}<p role="status">{authFde.mensajeCorreo}</p>{/if}
  <button type="button" class="b fantasma" onclick={() => void cerrarSesionEscritorio()}>Cerrar sesión</button>
  {#if authFde.error}<p class="error" role="alert">{authFde.error}</p>{/if}
</section>

<style>
  section { padding:24px; background:var(--panel); border:1px solid var(--linea); border-radius:var(--r-panel); }
  h2 { margin:0 0 12px; font-size:1rem; }
  form { display:grid; gap:12px; margin:20px 0; }
  label { font-size:var(--f-sec); }
  input { width:100%; min-width:0; padding:12px; border:1px solid var(--linea2); border-radius:var(--r-control); background:var(--campo); color:var(--txt); }
  p { color:var(--txt2); line-height:1.6; font-size:var(--f-sec); overflow-wrap:anywhere; }
  .error { color:var(--rojo); }
  @media(max-width:720px) { section { padding:16px; } }
</style>
