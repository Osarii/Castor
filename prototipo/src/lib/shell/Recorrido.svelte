<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import { tick } from 'svelte';
  import { pasosRecorrido, recorrido, terminarRecorrido } from './estadoRecorrido.svelte';
  import { focoDialogo } from '$lib/modulos/escucha/focoDialogo';
  import Portal from '$lib/ui/Portal.svelte';

  type Caja = { x: number; y: number; w: number; h: number };
  const MARGEN = 6, ANCHO = 340;
  let caja = $state<Caja | null>(null), vw = $state(1440), vh = $state(900), tarjeta = $state<HTMLElement>(), altoTarjeta = $state(180);
  const anchoTarjeta = $derived(Math.max(0, Math.min(ANCHO, vw - 24)));
  const paso = $derived(pasosRecorrido[recorrido.paso]);
  const ultimo = $derived(recorrido.paso === pasosRecorrido.length - 1);

  function medir() {
    vw = window.innerWidth; vh = window.innerHeight;
    const el = paso?.objetivo ? document.querySelector<HTMLElement>(`[data-recorrido="${paso.objetivo}"]`) : null;
    const r = el?.getBoundingClientRect();
    caja = r && r.width > 0 && r.height > 0 ? { x: r.left - MARGEN, y: r.top - MARGEN, w: r.width + MARGEN * 2, h: r.height + MARGEN * 2 } : null;
    altoTarjeta = tarjeta?.offsetHeight ?? 180;
  }

  // Coloca la tarjeta al lado del elemento con más espacio libre, sin salirse de la ventana.
  const pos = $derived.by(() => {
    if (!caja) return { x: (vw - anchoTarjeta) / 2, y: (vh - altoTarjeta) / 2 };
    const lim = (v: number, max: number) => Math.max(12, Math.min(v, max - 12));
    const derecha = vw - (caja.x + caja.w), abajo = vh - (caja.y + caja.h);
    // Zonas grandes (la bandeja): la tarjeta va abajo y centrada dentro de la zona.
    if (caja.w > vw * 0.45 && caja.h > vh * 0.45) return { x: lim(caja.x + (caja.w - anchoTarjeta) / 2, vw - anchoTarjeta), y: lim(caja.y + caja.h - altoTarjeta - 24, vh - altoTarjeta) };
    if (caja.y > vh / 2 && caja.y >= altoTarjeta + 24) return { x: lim(caja.x, vw - anchoTarjeta), y: lim(caja.y - altoTarjeta - 14, vh - altoTarjeta) };
    if (derecha >= anchoTarjeta + 24) return { x: caja.x + caja.w + 14, y: lim(caja.y, vh - altoTarjeta) };
    if (caja.x >= anchoTarjeta + 24) return { x: caja.x - anchoTarjeta - 14, y: lim(caja.y, vh - altoTarjeta) };
    if (abajo >= altoTarjeta + 24) return { x: lim(caja.x, vw - anchoTarjeta), y: caja.y + caja.h + 14 };
    return { x: lim(caja.x, vw - anchoTarjeta), y: lim(caja.y - altoTarjeta - 14, vh - altoTarjeta) };
  });

  function ir(d: number) {
    const n = recorrido.paso + d;
    if (n < 0) return;
    if (n >= pasosRecorrido.length) { terminarRecorrido(); return; }
    recorrido.paso = n;
  }
  function teclas(e: KeyboardEvent) {
    if (!recorrido.activo) return;
    if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); terminarRecorrido(); }
    else if (e.key === 'ArrowRight' || (e.key === 'Enter' && document.activeElement === tarjeta)) { e.preventDefault(); ir(1); }
    else if (e.key === 'ArrowLeft') { e.preventDefault(); ir(-1); }
  }
  $effect(() => { if (recorrido.activo) { void recorrido.paso; void tick().then(() => { medir(); tarjeta?.focus(); }); } });
</script>

<svelte:window onkeydowncapture={teclas} onresize={() => recorrido.activo && medir()} />

{#if recorrido.activo && paso}
  <Portal>
  <div transition:suave|global={{ soloOpacidad:true }} class="capa" role="presentation">
    {#if caja}
      <div class="foco" style:left="{caja.x}px" style:top="{caja.y}px" style:width="{caja.w}px" style:height="{caja.h}px"></div>
    {:else}
      <div class="velo"></div>
    {/if}
    <div transition:suave|global class="tarjeta" bind:this={tarjeta} tabindex="-1" role="dialog" use:focoDialogo={terminarRecorrido} aria-modal="true" aria-labelledby="rec-titulo" aria-describedby="rec-texto"
      style:left="{pos.x}px" style:top="{pos.y}px" style:width="{anchoTarjeta}px">
      {#key recorrido.paso}
        <div class="contenido" transition:suave>
          <span class="lbl">Paso {recorrido.paso + 1} de {pasosRecorrido.length}</span>
          <h2 id="rec-titulo">{paso.titulo}</h2>
          <p id="rec-texto">{paso.texto}</p>
          {#if paso.tecla}<span class="teclas">{#each paso.tecla.split(' ') as t (t)}<kbd>{t}</kbd>{/each}</span>{/if}
        </div>
      {/key}
      <div class="pie">
        <div class="puntos" aria-hidden="true">{#each pasosRecorrido as _, i (i)}<i class:on={i === recorrido.paso} class:visto={i < recorrido.paso}></i>{/each}</div>
        {#if !ultimo}<button class="b fantasma chico" onclick={terminarRecorrido}>Saltar</button>{/if}
        {#if recorrido.paso > 0}<button class="b chico" onclick={() => ir(-1)}>Atrás</button>{/if}
        <button class="b primario chico" onclick={() => ir(1)}>{ultimo ? 'Empezar' : 'Siguiente'}</button>
      </div>
    </div>
  </div>
  </Portal>
{/if}

<style>
  .capa { position: fixed; inset: 0; z-index: 80; }
  .velo { position: absolute; inset: 0; background: rgba(0, 0, 0, .58); animation:none; }
  .foco {
    position: absolute; border-radius: 12px; pointer-events: none;
    box-shadow: 0 0 0 9999px rgba(0, 0, 0, .58), 0 0 0 1.5px color-mix(in srgb, var(--txt) 55%, transparent);
  }
  .tarjeta {
    position: absolute; display: grid; gap: 12px; max-height: calc(100dvh - 24px); overflow: auto; padding: 16px; outline: none;
    border-radius: 14px; background: var(--panel); border: 1px solid var(--linea2);
    box-shadow: 0 24px 60px -18px rgba(0, 0, 0, .6), 0 1px 0 var(--resalte) inset;
    animation:none;
  }
  .contenido { display: grid; gap: 6px; animation:none; }
  h2 { margin: 2px 0 0; font-size: 1rem; letter-spacing: -.015em; }
  p { margin: 0; color: var(--txt2); font-size: var(--f-base); line-height: 1.55; }
  .teclas { display: flex; gap: 4px; margin-top: 2px; }
  .pie { display: flex; align-items: center; gap: 6px; }
  .puntos { display: flex; gap: 4px; margin-right: auto; }
  .puntos i { width: 6px; height: 6px; border-radius: 3px; background: var(--linea2); }
  .puntos i.visto { background: color-mix(in srgb, var(--txt3) 60%, transparent); }
  .puntos i.on { width: 16px; background: var(--pri); }
  @keyframes fundido { from { opacity: 0; } }
  @keyframes emerger { from { opacity: 0; transform: translateY(6px) scale(.98); } }
  @media (prefers-reduced-motion: reduce) { .foco, .tarjeta { transition: none; } }
</style>
