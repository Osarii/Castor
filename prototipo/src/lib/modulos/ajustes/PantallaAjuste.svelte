<script lang="ts">
  import type { Snippet } from 'svelte';
  import { onMount } from 'svelte';
  import { desde, fotogramas, mezclarTexto } from '$lib/ui/movimiento';

  let { titulo, detalle, alerta = false, acciones, encabezado, estado, mal = false, datos = [], dibujo, children, ocupado = false }: {
    titulo: string; detalle?: string;
    /** El detalle cuenta un problema. */
    alerta?: boolean;
    acciones?: Snippet;
    encabezado?: string; estado?: string; mal?: boolean;
    datos?: readonly (readonly [string, string])[];
    /** Recibe el ancho disponible en píxeles. */
    dibujo?: Snippet<[number]>;
    children?: Snippet; ocupado?: boolean;
  } = $props();
  const id = $props.id();
  let raiz: HTMLElement;
  let ancho = $state(0);
  const corte = 'polygon(0 0,100% 0,100% calc(100% - 22px),calc(100% - 13px) 100%,0 100%)';

  // El texto se arma letra por letra: con otro título hace falta otro elemento.
  const armar = (nodo: HTMLElement) => ({ destroy: mezclarTexto(nodo, { dur: .42 }).matar });

  onMount(() => {
    const hijos = (selector: string) => [...raiz.querySelectorAll<HTMLElement>(selector)];
    const marcha = [
      desde(hijos(':scope > .cabeza > :is(.texto > p, .acciones), .texto > p'), { x: -18, opacidad: 0 }, { dur: .32, retraso: .1, curva: 'expo.out' }),
      desde(hijos(':scope > .lineas > *'), { x: -34, opacidad: 0 }, { dur: .38, retraso: .16, escalonar: .05, curva: 'expo.out' }),
      ...hijos(':scope > .card > .escena').map(e => fotogramas(e, [
        { clipPath: 'polygon(0 49%,0 49%,0 50%,0 51%,0 51%)' },
        { clipPath: 'polygon(0 49%,100% 49%,100% 50%,calc(100% - 13px) 51%,0 51%)' },
        { clipPath: corte },
      ], .55, 'expo.out', .04)),
    ];
    return () => marcha.forEach(m => m.matar());
  });
</script>

<section class="pantalla-ajuste" bind:this={raiz} aria-labelledby={`${id}-titulo`} aria-busy={ocupado}>
  <header class="cabeza">
    <div class="texto">
      {#key titulo}<h1 id={`${id}-titulo`} use:armar>{titulo}</h1>{/key}
      {#if detalle}<p class:alerta>{detalle}</p>{/if}
    </div>
    {#if acciones}<div class="acciones">{@render acciones()}</div>{/if}
  </header>
  {#if dibujo}
    <div class="card">
      <div class="escena">
        {#if encabezado}<div class="enc"><b>{encabezado}</b>{#if estado}<span class:mal>{estado}</span>{/if}</div>
        <div class="regla" aria-hidden="true"></div>{/if}
        <div class="dibujo" bind:clientWidth={ancho}>{#if ancho}{@render dibujo(ancho)}{/if}</div>
        {#if datos.length}
          <div class="pie"><dl>{#each datos as [nombre, valor] (nombre)}<div><dt>{nombre}</dt><dd>{valor}</dd></div>{/each}</dl><i aria-hidden="true"></i></div>
        {/if}
      </div>
      <!-- El recorte de la card no deja pintar su borde: va encima. -->
      <svg class="marco" aria-hidden="true"><path d="M.5 .5H10000M.5 0V10000" /></svg>
    </div>
  {/if}
  {#if children}<div class="lineas" class:sola={!dibujo}>{@render children()}</div>{/if}
</section>

<style>
  .pantalla-ajuste { min-width:0; }
  .cabeza { display:flex; flex-wrap:wrap; align-items:end; justify-content:space-between; gap:14px 30px; }
  .texto { min-width:0; flex:1 1 320px; }
  h1 { margin:0; font:700 clamp(32px,4cqi,50px)/1.04 var(--titulo); letter-spacing:-.025em; color:var(--hoy-titulo); text-wrap:balance; overflow-wrap:anywhere; }
  .texto p { margin:8px 0 0; max-width:40em; font-size:16px; line-height:1.42; color:var(--txt2); overflow-wrap:anywhere; }
  .texto p.alerta { color:var(--hoy-rojo-texto); }
  .acciones { display:flex; flex-wrap:wrap; gap:10px; }
  .card { position:relative; margin:22px 0 14px; }
  .escena { position:relative; display:flex; flex-direction:column; overflow:clip; clip-path:polygon(0 0,100% 0,100% calc(100% - 22px),calc(100% - 13px) 100%,0 100%); background:var(--aj-card); }
  .marco { position:absolute; inset:0; width:100%; height:100%; pointer-events:none; overflow:hidden; }
  .marco path { fill:none; stroke:var(--aj-raya); stroke-width:1; }
  .enc { display:flex; align-items:center; justify-content:space-between; gap:16px; padding:13px 24px; border-bottom:1px solid var(--aj-raya); font-size:14px; }
  .enc b { display:flex; align-items:center; font-weight:600; color:var(--hoy-titulo); }
  .enc b::before { content:''; width:13px; height:11px; margin-inline-end:11px; background:var(--figura-lista); clip-path:polygon(0 0,35% 0,70% 50%,35% 100%,0 100%,35% 50%); }
  .enc span { display:flex; align-items:center; gap:9px; color:var(--txt2); text-align:end; }
  .enc span::before { content:''; flex:none; width:9px; height:9px; background:var(--figura-lista); transform:rotate(45deg) scale(.8); }
  .enc .mal { color:var(--hoy-rojo-texto); }
  .enc .mal::before { background:var(--figura-atencion); }
  .regla { height:9px; background:repeating-linear-gradient(90deg,var(--aj-hilo) 0 1px,transparent 1px 60px) 24px 0/100% 9px no-repeat,repeating-linear-gradient(90deg,var(--aj-hilo) 0 1px,transparent 1px 12px) 24px 0/100% 4px no-repeat; }
  .dibujo { position:relative; margin:20px clamp(16px,3cqi,38px) 24px; min-width:0; }
  .pie { display:flex; align-items:stretch; justify-content:space-between; padding:0 24px; border-top:1px solid var(--aj-raya); }
  dl { display:flex; flex:1; flex-wrap:wrap; margin:0; min-width:0; }
  dl div { flex:0 1 190px; flex-basis:min(190px,29%); min-width:0; padding:12px 18px 13px 0; }
  dl div + div { padding-inline-start:18px; background:linear-gradient(var(--aj-hilo),var(--aj-hilo)) 0 50%/1px 24px no-repeat; }
  dt { font-size:13px; color:var(--txt2); }
  dd { margin:1px 0 0; font:600 20px/1.15 var(--titulo); color:var(--hoy-titulo); font-variant-numeric:tabular-nums; overflow-wrap:anywhere; }
  .pie i { flex:none; align-self:center; width:84px; height:12px; background:repeating-linear-gradient(120deg,var(--aj-hilo) 0 3px,transparent 3px 9px); }
  .lineas.sola { margin-top:22px; }
  @container (max-width:620px) { .pie i { display:none; } dd { font-size:17px; } .enc { padding-inline:16px; } .pie { padding-inline:16px; } }
</style>
