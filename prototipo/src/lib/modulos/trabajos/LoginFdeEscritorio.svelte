<script lang="ts">
  import NombreMarca from '$lib/ui/NombreMarca.svelte';
  import Logo from '$lib/ui/Logo.svelte';
  import { momento } from '$lib/ui/movimiento';
  import { authFde, entrarConGithub, cancelarAccesoGithub } from '$lib/estado/authEscritorio.svelte';
  let { abrirPortal }: { abrirPortal: () => void } = $props();
</script>

<div class="login-esc">
  <aside class="identidad" aria-label="Quimera">
    <div class="marca"><span class="logo" aria-hidden="true"><Logo sobreOscuro /></span><NombreMarca /></div>
    <div class="ilustracion">
      {#await import('$lib/ui/DiagramaAgentes.svelte') then { default: DiagramaAgentes }}
        <DiagramaAgentes />
      {/await}
    </div>
  </aside>
  <section class="acceso" aria-labelledby="titulo-acceso">
    <div class="contenido" use:momento={{ soloCapas: true }}>
      <header data-momento-cabecera>
        <h1 id="titulo-acceso">Entra o crea tu cuenta</h1>
        <p>Tu escritorio para organizar proyectos y coordinar agentes de IA.</p>
      </header>
      <p data-momento-contenido>Continúa con tu cuenta de GitHub. Después puedes añadir o cambiar tu correo en Ajustes.</p>
      <button type="button" class="b primario grande ancho github" data-momento-acciones disabled={authFde.esperandoGithub} onclick={() => void entrarConGithub()}>
        <svg viewBox="0 0 24 24" aria-hidden="true"><path fill="currentColor" d="M12 2a10 10 0 0 0-3.16 19.49c.5.09.68-.22.68-.48v-1.86c-2.78.6-3.37-1.18-3.37-1.18-.45-1.16-1.11-1.47-1.11-1.47-.91-.62.07-.61.07-.61 1 .07 1.53 1.03 1.53 1.03.89 1.53 2.34 1.09 2.91.83.09-.65.35-1.09.64-1.34-2.22-.25-4.56-1.11-4.56-4.94 0-1.09.39-1.98 1.03-2.68-.1-.25-.45-1.27.1-2.65 0 0 .84-.27 2.75 1.02A9.6 9.6 0 0 1 12 6.82c.85 0 1.71.11 2.51.34 1.91-1.29 2.75-1.02 2.75-1.02.55 1.38.2 2.4.1 2.65.64.7 1.03 1.59 1.03 2.68 0 3.84-2.34 4.69-4.58 4.94.36.31.68.92.68 1.85v2.75c0 .27.18.58.69.48A10 10 0 0 0 12 2Z" /></svg>
        Continuar con GitHub
      </button>
      {#if authFde.esperandoGithub}
        <p role="status">{authFde.completandoGithub ? 'Completando tu sesión…' : 'Esperando al navegador del sistema… Completa el acceso y vuelve a Quimera.'}</p>
        {#if !authFde.completandoGithub}<button type="button" class="b ancho" onclick={cancelarAccesoGithub}>Cancelar</button>{/if}
      {/if}
      {#if authFde.error}<p class="error" role="alert">{authFde.error}</p>{/if}
      <div class="portal"><button type="button" class="b fantasma ancho" onclick={abrirPortal}>Abrir el portal público de reportes</button></div>
    </div>
  </section>
</div>

<style>
  .login-esc { display:grid; grid-template-columns:minmax(0, 1fr) minmax(0, 1fr); min-height:100%; width:100%; background:var(--superficie); }
  .identidad { display:grid; grid-template-rows:auto minmax(220px, 1fr); gap:18px; min-width:0; padding:32px clamp(16px, 4vw, 48px); --txt:var(--sobre-boton-pri); background:radial-gradient(ellipse at top left, color-mix(in srgb, var(--boton-pri) 20%, var(--sobre-pri)), var(--sobre-pri) 68%); border-right:1px solid color-mix(in srgb, var(--boton-pri) 35%, transparent); }
  .ilustracion { display:grid; place-items:center; min-height:0; }
  .marca { display:flex; align-items:center; gap:12px; font-size:2rem; }
  .logo { display:block; width:42px; height:42px; flex:none; }
  .acceso { display:grid; place-items:center; padding:48px 32px; }
  .contenido { width:min(390px, 100%); display:grid; gap:16px; }
  header { display:grid; gap:8px; padding-bottom:16px; border-bottom:1px solid var(--linea); }
  h1 { font-size:clamp(1.65rem, 2.8vw, 2.25rem); line-height:1.15; letter-spacing:-.025em; margin:0; text-wrap:balance; }
  p { margin:0; color:var(--txt2); line-height:1.6; }
  .marca, header, button { -webkit-user-select:none; user-select:none; }
  button.b { cursor:default; }
  .github { min-height:52px; display:flex; align-items:center; justify-content:center; gap:12px; margin-top:8px; }
  .github svg { width:22px; height:22px; flex:none; }
  .portal { border-top:1px solid var(--linea); padding-top:20px; margin-top:12px; }
  .error { color:var(--rojo); }
  @media(max-width:760px) {
    .login-esc { grid-template-columns:1fr; grid-template-rows:auto 1fr; }
    .identidad { grid-template-rows:auto 220px; padding:20px 16px 0; gap:4px; border-right:0; }
    .acceso { padding:24px 20px; }
  }
</style>
