<script lang="ts">
  import { getContext, onMount } from 'svelte';
  import { MediaQuery } from 'svelte/reactivity';
  import { accesibilidad } from '$lib/estado/accesibilidad.svelte';
  import IconoIa from '$lib/ui/IconoIa.svelte';
  import { formatMs, marcasTiempo, type Span } from './trazaModelo';

  let { spans, duracion, enVivo, corridaId, rotulo }: { spans: Span[]; duracion: number; enVivo: boolean; corridaId: string; rotulo: string } = $props();
  let tiempo = $state(0);
  let reproduciendo = $state(false);
  let ahora = $state(0);
  let documentoVisible = $state(false);
  const ventanaVisible = getContext<() => boolean>('quimera:ventana-visible') ?? (() => true);
  const visible = $derived(documentoVisible && ventanaVisible());
  onMount(() => {
    const actualizar = () => documentoVisible = !document.hidden;
    actualizar();
    document.addEventListener('visibilitychange', actualizar);
    return () => document.removeEventListener('visibilitychange', actualizar);
  });
  const mediaReducida = new MediaQuery('(prefers-reduced-motion: reduce)');
  const reducido = $derived(accesibilidad.reducirMovimiento || mediaReducida.current);
  const total = $derived(Math.max(duracion, enVivo ? ahora : 0, 1));
  const marcas = $derived(marcasTiempo(total));


  // El bucle de animación corre solo mientras algo avanza (en vivo o reproduciendo), y a cuadro completo; el cabezal se mueve con transform
  // (no con left) y el panel está aislado con contain, para que el repintado no parpadee ni trabe la página.
  const PASO_MS = 0;
  $effect(() => {
    if (reducido) { tiempo = duracion; ahora = duracion; reproduciendo = false; return; }
    if (!visible) return;
    if (!enVivo && !reproduciendo) return;
    let cuadro = 0;
    let ultimo = performance.now();
    const avanzar = (t: number) => {
      const delta = t - ultimo;
      if (delta >= PASO_MS) {
        ultimo = t;
        if (enVivo) {
          ahora = Math.max(ahora, duracion) + delta;
          tiempo = ahora;
        } else {
          tiempo = Math.min(duracion, tiempo + delta);
          if (tiempo >= duracion) { reproduciendo = false; return; }
        }
      }
      cuadro = requestAnimationFrame(avanzar);
    };
    cuadro = requestAnimationFrame(avanzar);
    return () => cancelAnimationFrame(cuadro);
  });

  $effect(() => {
    if (enVivo) { ahora = duracion; tiempo = duracion; reproduciendo = false; }
  });

  function alternar() {
    if (tiempo >= duracion) tiempo = 0;
    reproduciendo = !reproduciendo;
  }
</script>

<section class="traza" aria-label={rotulo}>
  <header><span class="punto" class:vivo={enVivo}></span><strong>{rotulo}</strong><code>{corridaId.slice(0, 8)}</code><small>{spans.length} invocaciones</small><span class="chip">{enVivo ? 'En curso' : 'Completada'}</span></header>
  <div class="grafico">
    <div class="regla"><span></span><div class="pista">{#each marcas as m}<span class="marca" style:left="{m / total * 100}%">{formatMs(m)}</span>{/each}</div><span></span></div>
    <div class="filas">
      <div class="guias" aria-hidden="true">{#each marcas as m}<i style:left="{m / total * 100}%"></i>{/each}<i class="cabezal" style:will-change={visible && (enVivo || reproduciendo) && !reducido ? 'transform' : 'auto'} style:transform="translateX({tiempo / total * 100 - 100}%)"></i></div>
      {#each spans as span (span.id)}
        {@const fin = span.estado === 'corriendo' ? Math.max(span.fin, ahora) : span.fin}
        <div class="fila" class:activa={span.estado === 'corriendo'}>
          <span class="nombre"><b class="icono">{#if span.agente === 'codex'}Cx{:else if span.agente === 'antigravity'}Ag{:else}<IconoIa proveedor="claude" tamano={14} />{/if}</b><span><code>{span.etiqueta}</code><small>{span.rol}</small></span></span>
          <div class="riel" role="img" aria-label="{span.agente}, {span.rol}: {span.estado === 'error' ? 'error' : span.estado === 'corriendo' ? 'en curso' : 'hecho'}, de {formatMs(span.inicio)} a {formatMs(span.fin)}">
            <i class="fantasma" style:left="{span.inicio / total * 100}%" style:width="{Math.max(0, (fin - span.inicio) / total * 100)}%"></i>
            <i class="barra" class:error={span.estado === 'error'} style:left="{span.inicio / total * 100}%" style:width="{Math.max(0, (Math.min(fin, tiempo) - span.inicio) / total * 100)}%"></i>
          </div>
          <code class:error={span.estado === 'error'}>{formatMs(fin - span.inicio)}</code>
        </div>
      {/each}
    </div>
  </div>
  <footer><button type="button" onclick={alternar} disabled={enVivo || !duracion || reducido} aria-label={reproduciendo ? 'Pausar reproducción' : 'Reproducir corrida'}>{reproduciendo ? 'Ⅱ' : '▶'}</button><input type="range" min="0" max={Math.max(1, duracion)} step="1" value={Math.min(tiempo, duracion)} disabled={enVivo} oninput={(e) => { tiempo = Number(e.currentTarget.value); reproduciendo = false; }} aria-label="Posición de reproducción" aria-valuetext={formatMs(tiempo)} /><code>{formatMs(tiempo)} / {formatMs(total)}</code></footer>
</section>

<style>
  .traza{contain:layout paint;background:var(--panel);color:var(--txt);border:1px solid var(--linea2);border-radius:14px;box-shadow:var(--sombra-panel);overflow:hidden;font: 0.75rem var(--sans)}
  header,footer{display:flex;align-items:center;gap:9px;padding:12px;border-bottom:1px solid var(--linea2)}header{flex-wrap:wrap}
  header strong{font-size: 0.8125rem} code,.regla{font-family:var(--mono)} header code,header small{color:var(--txt3)} header small{margin-left:auto;white-space:nowrap}
  .punto{height:8px;width:8px;border-radius:50%;background:var(--ok)} .punto.vivo{background:var(--atn)} .chip{border:1px solid var(--linea2);border-radius:20px;padding:3px 7px;white-space:nowrap;color:var(--txt2)}
  .grafico{padding:10px 12px}.regla,.fila{display:grid;grid-template-columns:100px minmax(0,1fr) 48px;gap:8px;align-items:center}.regla{height:22px;color:var(--txt3);font-size: 0.5625rem}.pista,.riel{position:relative}.marca{position:absolute;top:0;transform:translateX(-50%);white-space:nowrap}.marca:first-child{transform:none}.filas{position:relative}.guias{position:absolute;inset:0 56px 0 108px;pointer-events:none}.guias i{position:absolute;top:0;bottom:0;border-left:1px solid var(--linea2)}.guias .cabezal{left:0;width:100%;border-left:0;border-right:1px solid var(--pri);z-index:2}.fila{position:relative;min-height:38px;border-top:1px solid var(--linea2)}.fila.activa{background:color-mix(in srgb,var(--pri) 9%,transparent)}.nombre{display:flex;align-items:center;gap:6px;min-width:0}.nombre span{min-width:0}.nombre code{display:block;overflow:hidden;text-overflow:ellipsis}.nombre small{display:block;color:var(--txt3);font-size: 0.5625rem}.icono :global(svg){width:14px;height:14px}.icono{display:grid;place-items:center;flex:none;width:22px;height:22px;border-radius:6px;background:var(--linea2);font-size: 0.625rem}.riel{height:12px}.riel i{position:absolute;top:2px;height:8px;border-radius:4px}.fantasma{background:var(--linea2)}.barra{background:var(--pri)}.barra.error{background:var(--atn)}.fila>code{text-align:right;font-size: 0.625rem}.fila>code.error{color:var(--atn)} footer{border-top:1px solid var(--linea2);border-bottom:0}footer button{background:none;border:0;color:var(--txt);cursor:pointer}footer button:disabled{opacity:.5}footer input{flex:1;min-width:0;accent-color: var(--pri)}footer code{color:var(--txt2);white-space:nowrap;font-size: 0.625rem}
  @media(prefers-reduced-motion:reduce){*{animation:none!important;transition:none!important}}
</style>
