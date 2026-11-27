<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount, tick } from 'svelte';
  import Portal from '$lib/ui/Portal.svelte';
  import { nombreVentana, porcentaje, type LimitesUso, type VentanaUso } from './usoIa';

  let limites = $state<LimitesUso | null>(null);
  let error = $state('');
  let cargando = $state(false);
  let abierto = $state(false);
  let actualizado = $state(0);
  let ultimoIntento = 0;
  let ahora = $state(Date.now());
  let boton = $state<HTMLButtonElement>();
  let actualizarBoton = $state<HTMLButtonElement>();
  const principal = $derived(porcentaje(limites?.primary));

  async function actualizar() {
    if (cargando || document.visibilityState !== 'visible' || !boton?.getClientRects().length) return;
    cargando = true;
    ultimoIntento = Date.now();
    try {
      limites = await invoke<LimitesUso>('limites_codex');
      error = '';
      actualizado = Date.now();
    } catch (e) {
      limites = null;
      error = String(e);
    } finally { cargando = false; }
  }
  function abrir() {
    abierto = true;
    ahora = Date.now();
    void tick().then(() => actualizarBoton?.focus());
  }
  function cerrar() { abierto = false; void tick().then(() => boton?.focus()); }
  function reinicio(ventana?: VentanaUso | null) {
    return ventana?.resetsAt && Number.isFinite(ventana.resetsAt) ? new Date(ventana.resetsAt * 1000).toLocaleString('es', { day: 'numeric', month: 'numeric', hour: '2-digit', minute: '2-digit' }) : null;
  }
  onMount(() => {
    if (!('__TAURI_INTERNALS__' in window)) return;
    const inicio = window.setTimeout(() => void actualizar(), 2500);
    const intervalo = window.setInterval(() => {
      if (abierto) ahora = Date.now();
      if (document.visibilityState === 'visible' && Date.now() - ultimoIntento >= 300_000) void actualizar();
    }, 60_000);
    const alVolver = () => { if (document.visibilityState === 'visible' && Date.now() - ultimoIntento >= 300_000) void actualizar(); };
    document.addEventListener('visibilitychange', alVolver);
    return () => { clearTimeout(inicio); clearInterval(intervalo); document.removeEventListener('visibilitychange', alVolver); };
  });
</script>

<svelte:window onkeydown={(e) => { if (abierto && e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); cerrar(); } }} />

<button bind:this={boton} class="isla" aria-label={`Uso de IA: Codex ${principal == null ? 'sin dato' : `${principal}% usado`}`} aria-haspopup="dialog" aria-expanded={abierto} onclick={abrir}>
  <span class="marca" aria-hidden="true">C</span><span>Codex</span><strong>{principal == null ? '—' : `${principal}%`}</strong>
  <span class="anillo" class:sin-dato={principal == null} style={`--uso:${principal ?? 0}%`} aria-hidden="true"></span>
</button>

{#if abierto}
  <Portal>
    <button class="fuera" aria-label="Cerrar uso de IA" tabindex="-1" onclick={cerrar}></button>
    <div class="detalle" role="dialog" aria-label="Uso de IA" aria-modal="true" tabindex="-1" onkeydown={(e) => { if (e.key === 'Tab') { e.preventDefault(); actualizarBoton?.focus(); } }}>
      <header><h2>Uso de IA</h2><button bind:this={actualizarBoton} class="actualizar" disabled={cargando} onclick={() => void actualizar()}>{cargando ? 'Actualizando…' : 'Actualizar'}</button></header>
      <div class="tarjeta">
        <div class="fila"><span class="marca" aria-hidden="true">C</span><div><h3>Codex</h3><small>{nombreVentana(limites?.primary)}</small></div><strong>{principal == null ? 'Sin dato' : `${principal}%`}</strong></div>
        {#if principal != null}<span class="usado">usado</span><div class="barra" role="meter" aria-label="Cuota usada de Codex" aria-valuemin="0" aria-valuemax="100" aria-valuenow={principal}><span style:width={`${principal}%`}></span></div>{/if}
        {#if reinicio(limites?.primary)}<p>Reinicia {reinicio(limites?.primary)}</p>{/if}
        {#if limites?.secondary}<div class="secundaria"><strong>{nombreVentana(limites.secondary)} · {porcentaje(limites.secondary) == null ? 'Sin dato' : `${porcentaje(limites.secondary)}%`}</strong>{#if reinicio(limites.secondary)}<span>Reinicia {reinicio(limites.secondary)}</span>{/if}</div>{/if}
        {#if error}<p role="status">{error}</p>{/if}
      </div>
      <p class="nota">Claude y Antigravity: límites no disponibles mediante sus CLI.</p>
      <footer>{#if actualizado}Actualizado hace {Math.floor((ahora - actualizado) / 60_000)} min{:else if cargando}Consultando Codex…{:else}Sin actualización{/if}</footer>
    </div>
  </Portal>
{/if}

<style>
  .isla { display:flex; align-items:center; gap:7px; flex:none; height:30px; padding:3px 9px 3px 5px; border:1px solid var(--linea2); border-radius:999px; background:var(--panel); color:var(--txt); font-size:var(--f-sec); white-space:nowrap; box-shadow:var(--sombra-tarjeta); }
  .isla:hover,.isla:focus-visible,.actualizar:hover { background:var(--hover); }
  .isla strong { font-variant-numeric:tabular-nums; }
  .marca { display:grid; place-items:center; width:22px; height:22px; flex:none; border-radius:7px; background:var(--panel-2); color:var(--pri-t); font-weight:800; font-size:.75rem; }
  .anillo { width:17px; height:17px; border-radius:50%; background:conic-gradient(var(--pri-t) var(--uso),var(--linea2) 0); mask:radial-gradient(farthest-side,transparent 57%,#000 62%); }
  .anillo.sin-dato { background:var(--linea2); }
  .fuera { position:fixed; inset:0; width:100%; height:100%; cursor:default; background:transparent; }
  .detalle { position:fixed; top:58px; left:50%; transform:translateX(-50%); width:min(360px,calc(100vw - 24px)); max-height:calc(100dvh - 70px); overflow:auto; padding:16px; border:1px solid var(--linea2); border-radius:16px; background:var(--panel); color:var(--txt); box-shadow:var(--sombra-menu); font-size:var(--f-sec); }
  header,.fila,.secundaria { display:flex; align-items:center; gap:10px; }
  header { justify-content:space-between; margin-bottom:14px; }
  h2,h3,p { margin:0; }
  h2 { font-size:1rem; } h3 { font-size:.875rem; }
  .actualizar { padding:6px 10px; border:1px solid var(--linea2); border-radius:8px; color:var(--txt); }
  .actualizar:disabled { opacity:.6; }
  .tarjeta { padding:13px; border:1px solid var(--linea); border-radius:12px; background:var(--campo); }
  .fila .marca { width:32px; height:32px; font-size:1rem; }
  .fila div { display:grid; gap:1px; } .fila small,.tarjeta p,.nota,footer,.usado { color:var(--txt2); }
  .fila strong { margin-left:auto; font-size:1.25rem; font-variant-numeric:tabular-nums; }
  .usado { display:block; text-align:right; }
  .barra { height:6px; margin:10px 0 8px; border-radius:99px; background:var(--linea2); overflow:hidden; }
  .barra span { display:block; height:100%; border-radius:inherit; background:var(--pri-t); }
  .secundaria { justify-content:space-between; flex-wrap:wrap; border-top:1px solid var(--linea); margin-top:12px; padding-top:10px; }
  .nota { margin-top:12px; line-height:1.4; }
  footer { margin-top:12px; font-size:.75rem; }
</style>
