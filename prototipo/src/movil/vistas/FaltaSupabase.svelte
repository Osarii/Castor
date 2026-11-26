<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  import Logo from '$lib/ui/Logo.svelte';
</script>

<section class="movil-card falta" role="alert">
  <div class="falta-top">
    <span class="logo-f" aria-hidden="true"><Logo /></span>
    <div>
      <span class="mono">Configuración pendiente</span>
      <h1 class="movil-h1">Falta configurar Supabase</h1>
    </div>
  </div>

  <p class="movil-sub">
    Para conectar Quimera móvil con tu base de datos real, crea el archivo <code>.env.local</code> en <code>prototipo/</code> con estas dos variables:
  </p>

  <pre class="bloque-env">VITE_SUPABASE_URL=https://gtfgzdrdlaviiflsxanb.supabase.co
VITE_SUPABASE_ANON_KEY=tu_clave_publica_anon</pre>

  <p class="nota">
    Usa únicamente la clave pública <code>anon</code> del proyecto (nunca la clave privada de servicio) y reinicia el servidor.
  </p>

  <div class="movil-priv">
    <Icono nombre="candado" />
    <span>Sin analíticas. Tu audio no se comparte.</span>
  </div>
</section>

<style>
  .falta { display: grid; gap: 12px; }
  .falta-top { display: flex; align-items: center; gap: 12px; }
  .logo-f { width: 42px; height: 42px; flex: none; }
  .bloque-env {
    margin: 0;
    padding: 12px;
    border-radius: 12px;
    background: var(--panel-2);
    border: 1px solid var(--linea2);
    font: 500 0.75rem/1.5 var(--mono);
    overflow-x: auto;
    color: var(--txt);
  }
  .nota { margin: 0; font-size: 0.8125rem; color: var(--txt2); line-height: 1.45; }
  code { font-family: var(--mono); font-size: 0.75rem; }
</style>
