<script>
  let token = $state('');
  let error = $state('');
  let enviando = $state(false);
  async function ingresar(event) {
    event.preventDefault();
    enviando = true; error = '';
    try {
      const resp = await fetch('/api/login', { method: 'POST', headers: { 'Content-Type': 'application/json' }, credentials: 'same-origin', body: JSON.stringify({ token }) });
      if (!resp.ok) { error = resp.status === 429 ? 'Demasiados intentos. Espera un minuto.' : 'Token incorrecto.'; return; }
      location.reload();
    } catch { error = 'No se pudo conectar con Weir.'; }
    finally { enviando = false; }
  }
</script>
<main class="login"><form onsubmit={ingresar}><h1>Acceso a Weir</h1><p>Ingresa tu token de acceso.</p><label for="token">Token</label><input id="token" type="password" autocomplete="current-password" bind:value={token} required/><button disabled={enviando}>{enviando ? 'Ingresando…' : 'Ingresar'}</button>{#if error}<p role="alert">{error}</p>{/if}</form></main>
<style>
  .login { min-height:100vh; display:grid; place-items:center; background:#f7f7f5; color:#202020; font-family:Inter,system-ui,sans-serif }
  form { display:grid; gap:1rem; width:min(22rem,calc(100vw - 2rem)); padding:2rem; background:white; border:1px solid #deded9; border-radius:12px }
  h1 { margin:0; font-size:1.5rem } p { margin:0 } label { font-weight:600 } input { padding:.75rem; border:1px solid #a8a8a2; border-radius:6px } button { padding:.8rem; border:0; border-radius:6px; background:#222; color:white; cursor:pointer } button:disabled { opacity:.6 }
</style>
