<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import NombreMarca from '$lib/ui/NombreMarca.svelte';
  import Logo from '$lib/ui/Logo.svelte';
  import { authFde, entrarConGithub, cancelarAccesoGithub } from '$lib/estado/authEscritorio.svelte';
  let { abrirPortal }: { abrirPortal: () => void } = $props();
</script>

<div class="login-esc">
  <aside class="identidad" aria-label="Quimera">
    <div class="marca"><span class="logo" aria-hidden="true"><Logo /></span><NombreMarca /></div>
    <svg class="trazos" viewBox="0 0 600 800" fill="none" aria-hidden="true">
      <g><path d="M-180 720C80 730 25 60 330 180S490 680 800 120" /><path d="M-200 650C70 660 50 10 340 130S520 620 820 70" /><path d="M-220 580C60 590 75-40 350 80S550 560 840 20" /></g>
    </svg>
  </aside>
  <section class="acceso" aria-labelledby="titulo-acceso">
    <div class="contenido">
      <div class="marca compacta"><span class="logo" aria-hidden="true"><Logo /></span><NombreMarca /></div>
      <h1 id="titulo-acceso">Entrá o creá tu cuenta</h1>
      <p>Continuá con tu cuenta de GitHub. Después podés añadir o cambiar tu correo en Ajustes.</p>
      <button type="button" class="b primario grande ancho github" disabled={authFde.esperandoGithub} onclick={() => void entrarConGithub()}>
        <svg viewBox="0 0 24 24" aria-hidden="true"><path fill="currentColor" d="M12 2a10 10 0 0 0-3.16 19.49c.5.09.68-.22.68-.48v-1.86c-2.78.6-3.37-1.18-3.37-1.18-.45-1.16-1.11-1.47-1.11-1.47-.91-.62.07-.61.07-.61 1 .07 1.53 1.03 1.53 1.03.89 1.53 2.34 1.09 2.91.83.09-.65.35-1.09.64-1.34-2.22-.25-4.56-1.11-4.56-4.94 0-1.09.39-1.98 1.03-2.68-.1-.25-.45-1.27.1-2.65 0 0 .84-.27 2.75 1.02A9.6 9.6 0 0 1 12 6.82c.85 0 1.71.11 2.51.34 1.91-1.29 2.75-1.02 2.75-1.02.55 1.38.2 2.4.1 2.65.64.7 1.03 1.59 1.03 2.68 0 3.84-2.34 4.69-4.58 4.94.36.31.68.92.68 1.85v2.75c0 .27.18.58.69.48A10 10 0 0 0 12 2Z" /></svg>
        Continuar con GitHub
      </button>
      {#if authFde.esperandoGithub}
        <p role="status">{authFde.completandoGithub ? 'Completando tu sesión…' : 'Esperando al navegador del sistema… Completá el acceso y volvé a Quimera.'}</p>
        {#if !authFde.completandoGithub}<button type="button" class="b ancho" onclick={cancelarAccesoGithub}>Cancelar</button>{/if}
      {/if}
      {#if authFde.error}<p transition:suave|global class="error" role="alert">{authFde.error}</p>{/if}
      <div class="portal"><button type="button" class="b fantasma ancho" onclick={abrirPortal}>Abrir el portal público de reportes</button></div>
    </div>
  </section>
</div>

<style>
  .login-esc { display:grid; grid-template-columns:minmax(0, 1fr) minmax(0, 1fr); min-height:100%; width:100%; background:var(--superficie); }
  .identidad { position:relative; overflow:hidden; min-height:100%; padding:48px; background:var(--escritorio); }
  .marca { position:relative; z-index:1; display:flex; align-items:center; gap:12px; font-size:2rem; }
  .logo { display:block; width:42px; height:42px; flex:none; }
  .trazos { position:absolute; inset:0; width:100%; height:100%; color:var(--txt2); opacity:.28; stroke:currentColor; stroke-width:1.5; }
  .trazos g { animation:fluir 28s ease-in-out infinite alternate; transform-origin:center; }
  @keyframes fluir { from { transform:translateY(16px) rotate(-4deg); } to { transform:translateY(-16px) rotate(4deg); } }
  :global([data-oculta]) .trazos g { animation-play-state:paused; }
  :global([data-estimulacion="reducida"]) .trazos g { animation:none; }
  @media(prefers-reduced-motion:reduce) { .trazos g { animation:none; } }
  .acceso { display:grid; place-items:center; padding:80px 32px; }
  .contenido { width:min(390px, 100%); display:grid; gap:20px; }
  .compacta { display:none; margin-bottom:16px; }
  h1 { font-size:clamp(1.65rem, 2.8vw, 2.25rem); line-height:1.15; letter-spacing:-.025em; margin:0; text-wrap:balance; }
  p { margin:0; color:var(--txt2); line-height:1.6; }
  .github { min-height:52px; display:flex; align-items:center; justify-content:center; gap:12px; margin-top:8px; }
  .github svg { width:22px; height:22px; flex:none; }
  .portal { border-top:1px solid var(--linea); padding-top:20px; margin-top:12px; }
  .error { color:var(--rojo); }
  @media(max-width:760px) { .login-esc { grid-template-columns:1fr; } .identidad { display:none; } .compacta { display:flex; } .acceso { padding:80px 24px 40px; } }
</style>
