<script lang="ts">
  import { formatoDuracion, limitar } from '$lib/ui/trazaTiempo';
  import { porcentajeTraza } from './trazaLineaTiempoModelo';

  let { total, tiempo, marcas, ancho = $bindable(0), mover }: {
    total: number; tiempo: number; marcas: { tiempo: number; posicion: number }[]; ancho?: number;
    mover: (tiempo: number) => void;
  } = $props();
  let puntero: number | undefined;

  function buscar(evento: PointerEvent & { currentTarget: HTMLElement }) {
    const rect = evento.currentTarget.getBoundingClientRect();
    if (rect.width) mover(limitar((evento.clientX - rect.left) / rect.width, 1) * total);
  }

  function inicio(evento: PointerEvent & { currentTarget: HTMLElement }) {
    if (!evento.isPrimary || evento.button !== 0 || !total) return;
    puntero = evento.pointerId;
    evento.currentTarget.setPointerCapture(puntero);
    evento.currentTarget.focus({ preventScroll: true });
    buscar(evento);
  }

  function teclas(evento: KeyboardEvent) {
    if (evento.metaKey || evento.ctrlKey || evento.altKey || !total) return;
    const paso = Math.max(1, total / 50);
    const destinos: Record<string, number> = {
      ArrowRight: tiempo + paso, ArrowUp: tiempo + paso,
      ArrowLeft: tiempo - paso, ArrowDown: tiempo - paso,
      PageUp: tiempo + paso * 5, PageDown: tiempo - paso * 5, Home: 0, End: total,
    };
    if (!Object.hasOwn(destinos, evento.key)) return;
    evento.preventDefault();
    mover(limitar(destinos[evento.key], total));
  }
</script>

<div class="regla" role="slider" tabindex="0" aria-label="Cabezal de la línea de tiempo"
  aria-valuemin={0} aria-valuemax={total} aria-valuenow={tiempo}
  aria-valuetext={formatoDuracion(tiempo, true)} bind:clientWidth={ancho}
  onkeydown={teclas} onpointerdown={inicio} onpointermove={evento => { if (evento.pointerId === puntero) buscar(evento); }}
  onlostpointercapture={evento => { if (evento.pointerId === puntero) puntero = undefined; }}>
  {#each marcas as marca (marca.tiempo)}
    <span aria-hidden="true" class="marca" style:left={`${marca.posicion}%`}>
      {marca.tiempo ? formatoDuracion(marca.tiempo).replace(/\.0+(?= s$)/, '').replace('.', ',') : '0 s'}
    </span>
  {/each}
  <span class="cabezal" aria-hidden="true" style:left={`clamp(0px, ${porcentajeTraza(tiempo, total)}%, 100% - 1px)`}></span>
</div>

<style>
  .regla { position:relative; min-width:0; height:30px; touch-action:none; cursor:default; }
  .regla:focus-visible { outline-offset:-2px; }
  .marca { position:absolute; bottom:0; padding:0 0 6px 4px; border-left:1px solid color-mix(in srgb, var(--linea2) 55%, transparent); color:var(--txt3); font-size:10.5px; font-weight:500; white-space:nowrap; }
  .marca:not(:first-child) { transform:translateX(-50%); border-left:0; padding-left:0; }
  .marca:not(:first-child)::after { content:''; position:absolute; bottom:0; left:50%; height:4px; border-left:1px solid color-mix(in srgb, var(--linea2) 55%, transparent); }
  .cabezal { position:absolute; inset-block:0; border-left:1.5px solid color-mix(in srgb, var(--traza-en-curso) 78%, var(--focus-line)); }
  .cabezal::after { content:''; position:absolute; top:4px; width:7px; height:7px; border-radius:999px; background:var(--traza-en-curso); transform:translateX(-50%); box-shadow:0 0 8px color-mix(in srgb, var(--traza-en-curso) 65%, transparent); }
</style>
