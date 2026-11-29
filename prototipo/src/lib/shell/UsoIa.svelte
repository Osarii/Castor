<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount, tick } from 'svelte';
  import Portal from '$lib/ui/Portal.svelte';
  import IconoIa from '$lib/ui/IconoIa.svelte';
  import { nombreVentana, porcentaje, reinicio, type GrupoUso, type LimitesUso } from './usoIa';

  let grupos = $state<GrupoUso[]>([
    { name: 'Codex' },
    { name: 'Claude' },
    { name: 'Antigravity · Gemini' },
    { name: 'Antigravity · Claude y GPT' }
  ]);
  const iconos = ['codex', 'claude', 'antigravity-gemini', 'antigravity-mixto'] as const;
  let cargando = $state(false);
  let abierto = $state(false);
  let actualizado = $state(0);
  let ultimoIntento = 0;
  let ahora = $state(Date.now());
  let boton = $state<HTMLButtonElement>();
  let actualizarBoton = $state<HTMLButtonElement>();

  async function actualizar() {
    if (cargando || document.visibilityState !== 'visible' || !boton?.getClientRects().length) return;
    cargando = true;
    ultimoIntento = Date.now();
    const resultados = await Promise.allSettled([
      invoke<LimitesUso>('limites_codex'),
      invoke<GrupoUso>('uso_claude'),
      invoke<GrupoUso[]>('uso_antigravity')
    ]);
    const [codex, claude, agy] = resultados;
    // Mismo orden que las tarjetas: Codex, Claude y los dos grupos de Antigravity.
    const datos: (LimitesUso | undefined)[] = [
      codex.status === 'fulfilled' ? codex.value : undefined,
      claude.status === 'fulfilled' ? claude.value : undefined,
      ...(agy.status === 'fulfilled' ? agy.value : []),
    ];
    grupos = grupos.map((grupo, i) => ({ ...grupo, primary: datos[i]?.primary ?? null, secondary: datos[i]?.secondary ?? null }));
    actualizado = Date.now();
    ahora = actualizado;
    cargando = false;
  }
  function abrir() { abierto = true; ahora = Date.now(); void tick().then(() => actualizarBoton?.focus()); }
  function cerrar() { abierto = false; void tick().then(() => boton?.focus()); }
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

<button bind:this={boton} class="isla" title="Uso de IA" aria-label={`Uso de IA: ${grupos.map(g => `${g.name} ${porcentaje(g.primary) == null ? 'sin dato' : `${porcentaje(g.primary)}% usado`}`).join(', ')}`} aria-haspopup="dialog" aria-expanded={abierto} onclick={abrir}>
  <span class="titulo-isla">IA</span>
  {#each grupos as grupo, i}
    {@const valor = porcentaje(grupo.primary)}
    <span class="resumen" title={`${grupo.name}: ${valor == null ? 'Sin dato' : `${valor}% usado`}`}><span class="marca"><IconoIa proveedor={iconos[i]} tamano={16} /></span><strong>{valor == null ? '—' : `${Math.round(valor)}%`}</strong><span class="anillo" class:sin-dato={valor == null} style={`--uso:${valor ?? 0}%`} aria-hidden="true"></span></span>
  {/each}
</button>

{#if abierto}
  <Portal>
    <button class="fuera" aria-label="Cerrar uso de IA" tabindex="-1" onclick={cerrar}></button>
    <div class="detalle" role="dialog" aria-label="Uso de IA" aria-modal="true" tabindex="-1" onkeydown={(e) => { if (e.key === 'Tab') { e.preventDefault(); actualizarBoton?.focus(); } }}>
      <header><div><small>CUOTAS DE SUSCRIPCIÓN</small><h2>Uso de IA</h2></div><button bind:this={actualizarBoton} class="actualizar" disabled={cargando} onclick={() => void actualizar()}>{cargando ? 'Actualizando…' : 'Actualizar'}</button></header>
      <div class="tarjetas">
        {#each grupos as grupo, i}
          {@const valor = porcentaje(grupo.primary)}
          <section class="tarjeta" aria-label={grupo.name}>
            <div class="fila"><span class="marca grande"><IconoIa proveedor={iconos[i]} tamano={24} /></span><div><h3>{grupo.name}</h3><small>{nombreVentana(grupo.primary)}</small></div><strong>{valor == null ? 'Sin dato' : `${valor}%`}</strong></div>
            <div class="barra" role="meter" aria-label={`Cuota usada de ${grupo.name}`} aria-valuemin="0" aria-valuemax="100" aria-valuenow={valor ?? undefined}><span style:width={`${valor ?? 0}%`}></span></div>
            <div class="pie"><span>{valor == null ? 'Cuota no disponible' : 'usado'}</span>{#if reinicio(grupo.primary)}<span>Reinicia {reinicio(grupo.primary)}</span>{/if}</div>
            {#if grupo.secondary}
              {@const semanal = porcentaje(grupo.secondary)}
              <div class="semana"><span>Semanal</span><strong>{semanal == null ? 'Sin dato' : `${semanal}% usado`}</strong></div>
              <div class="barra secundaria" role="meter" aria-label={`Cuota semanal usada de ${grupo.name}`} aria-valuemin="0" aria-valuemax="100" aria-valuenow={semanal ?? undefined}><span style:width={`${semanal ?? 0}%`}></span></div>
              {#if reinicio(grupo.secondary)}<div class="pie"><span>Reinicia {reinicio(grupo.secondary)}</span></div>{/if}
            {/if}
          </section>
        {/each}
      </div>
      <footer>{#if actualizado}Actualizado hace {Math.floor((ahora - actualizado) / 60_000)} min{:else if cargando}Consultando cuotas…{:else}Sin actualización{/if}</footer>
    </div>
  </Portal>
{/if}

<style>
  .isla{overflow:hidden;display:flex;align-items:center;gap:3px;flex:none;height:32px;padding:3px 7px;border:1px solid var(--linea2);border-radius:999px;background:var(--panel);background-clip:padding-box;color:var(--txt);white-space:nowrap;box-shadow:var(--sombra-tarjeta);font-size:var(--f-sec)}
  @container barra-titulo (max-width:118.75rem){.isla{min-width:36px;min-height:36px;justify-content:center}.resumen{display:none}}
  .isla:hover,.isla:focus-visible,.actualizar:hover{background:var(--hover)}
  .titulo-isla{font-size:.65rem;font-weight:800;color:var(--txt2);padding:0 3px}
  .resumen{display:flex;align-items:center;gap:4px;padding:0 5px;border-left:1px solid var(--linea);font-variant-numeric:tabular-nums}
  .marca{display:grid;place-items:center;width:19px;height:19px;flex:none;border-radius:6px;background:var(--panel-2);color:var(--txt)}
  .anillo{width:15px;height:15px;flex:none;border-radius:50%;background:conic-gradient(var(--pri-t) var(--uso),var(--linea2) 0);mask:radial-gradient(farthest-side,transparent 54%,#000 59%)}
  .anillo.sin-dato{background:var(--linea2)}
  .fuera{position:fixed;inset:0;width:100%;height:100%;cursor:default;background:transparent}
  .detalle{position:fixed;bottom:var(--borde-barra-inferior,72px);left:50%;transform:translateX(-50%);width:min(480px,calc(100vw - 24px));max-height:calc(100dvh - var(--borde-barra-superior,72px) - var(--borde-barra-inferior,72px));overflow:auto;padding:16px;border:1px solid var(--linea2);border-radius:16px;background:var(--panel);color:var(--txt);box-shadow:var(--sombra-menu);font-size:var(--f-sec)}
  header,.fila,.semana,.pie{display:flex;align-items:center;gap:10px}header{justify-content:space-between;margin-bottom:14px}header small{color:var(--txt2);letter-spacing:.09em;font-size:.62rem;font-weight:800}h2,h3{margin:0}h2{font-size:1.125rem}h3{font-size:.875rem}
  .actualizar{padding:6px 10px;border:1px solid var(--linea2);border-radius:8px;color:var(--txt)}.actualizar:disabled{opacity:.6}
  .tarjetas{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:9px}.tarjeta{min-width:0;padding:12px;border:1px solid var(--linea);border-radius:12px;background:var(--campo)}
  .grande{width:30px;height:30px;font-size:1rem}.fila>div{display:grid;gap:1px;min-width:0}.fila small,.pie,footer,.semana{color:var(--txt2)}.fila small{font-size:.7rem}.fila strong{margin-left:auto;font-size:1rem;font-variant-numeric:tabular-nums;white-space:nowrap}
  .barra{height:6px;margin:11px 0 5px;border-radius:99px;background:var(--linea2);overflow:hidden}.barra span{display:block;height:100%;border-radius:inherit;background:var(--pri-t)}.barra.secundaria{margin:6px 0 5px}.barra.secundaria span{background:var(--azul-texto)}
  .pie{justify-content:space-between;flex-wrap:wrap;font-size:.68rem}.semana{justify-content:space-between;border-top:1px solid var(--linea);margin-top:11px;padding-top:9px;font-size:.75rem}.semana strong{color:var(--txt);font-variant-numeric:tabular-nums}footer{margin-top:12px;font-size:.75rem}
  @media(max-width:450px){.tarjetas{grid-template-columns:1fr}}
  @media(max-width:920px){.isla{gap:1px;padding-inline:4px}.titulo-isla,.resumen strong{display:none}.resumen{padding:0 3px}}
</style>
