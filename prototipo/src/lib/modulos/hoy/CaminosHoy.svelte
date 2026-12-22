<script lang="ts">
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { untrack } from 'svelte';
  import { lienzoVisible } from '$lib/ui/movimiento/lienzoVisible';
  import { alfaCamino, apotema, caminosPortada, DURACION_RECORRIDO, ENTRADA_CAMINO, recorrido, type TramoCamino } from './caminosHoyModelo';

  let { figura, texto, lados, activo = true }: {
    figura?: HTMLElement;
    texto?: HTMLElement;
    lados: number;
    /** Al apagarse, los caminos se recogen hacia la figura; al volver, crecen desde ella. */
    activo?: boolean;
  } = $props();

  // El parpadeo es lento: con 30 cuadros alcanza.
  const INTERVALO = 1000 / 30 - .5;
  // Solo un cambio real de cantidad vuelve a preparar los caminos.
  const cuantos = $derived(lados);
  let canvas: HTMLCanvasElement;
  let alternar: ((ver: boolean) => void) | undefined;
  $effect(() => { const ver = activo; alternar?.(ver); });

  $effect(() => {
    const ctx = canvas.getContext('2d');
    if (!ctx || !figura || !texto) return;
    const f = figura, t = texto, n = cuantos;
    let tramos: TramoCamino[] = [], colores: string[] = [], junta = 1;
    let pendiente = true, ultimo = -Infinity, inicio: number | undefined;
    let estado: 'dentro' | 'sale' | 'fuera' = untrack(() => activo) ? 'dentro' : 'fuera';
    let crece = false, salida: number | undefined, ultimoMs = 0;

    function pintar(ms: number | null, hasta = 1) {
      const escala = Math.min(2, window.devicePixelRatio || 1), ancho = canvas.clientWidth, alto = canvas.clientHeight;
      if (!ctx || !ancho || !alto) return;
      const w = Math.round(ancho * escala), h = Math.round(alto * escala);
      if (canvas.width !== w || canvas.height !== h) { canvas.width = w; canvas.height = h; }
      ctx.setTransform(escala, 0, 0, escala, 0, 0);
      ctx.clearRect(0, 0, ancho, alto);
      if (hasta <= 0) return;
      ctx.save();
      if (hasta < 1) {
        const desde = f.offsetLeft + f.offsetWidth / 2;
        ctx.beginPath();
        ctx.rect(0, 0, desde + (ancho - desde) * hasta, alto);
        ctx.clip();
      }
      ctx.lineJoin = 'round';
      ctx.lineWidth = junta;
      for (const { puntos, tono, espera } of tramos) {
        ctx.beginPath();
        for (const [i, [x, y]] of puntos.entries()) ctx[i ? 'lineTo' : 'moveTo'](x, y);
        ctx.closePath();
        ctx.globalAlpha = alfaCamino(ms, espera);
        ctx.fillStyle = colores[tono];
        ctx.fill();
        // El contorno se recorta: deja ver el fondo en cualquier tema.
        ctx.globalCompositeOperation = 'destination-out';
        ctx.globalAlpha = 1;
        ctx.stroke();
        ctx.globalCompositeOperation = 'source-over';
      }
      ctx.restore();
    }

    const reloj = lienzoVisible(canvas, ahora => {
      if (movimientoReducido() || !document.hasFocus()) {
        if (estado === 'sale') { estado = 'fuera'; pendiente = true; }
        if (pendiente) pintar(null, estado === 'fuera' ? 0 : 1);
        pendiente = false;
        return false;
      }
      if (estado === 'fuera') {
        if (pendiente) pintar(null, 0);
        pendiente = false;
        return false;
      }
      if (estado === 'sale') {
        salida ??= ahora;
        const queda = 1 - recorrido(ahora - salida);
        pintar(ultimoMs, queda);
        if (queda <= 0) estado = 'fuera';
        return estado === 'sale';
      }
      const creciendo = crece && (inicio === undefined || ahora - inicio < DURACION_RECORRIDO);
      if (!pendiente && !creciendo && ahora - ultimo < INTERVALO) return true;
      ultimo = ahora;
      pendiente = false;
      inicio ??= ahora;
      ultimoMs = ahora - inicio + (crece ? ENTRADA_CAMINO : 0);
      pintar(ultimoMs, crece ? recorrido(ahora - inicio) : 1);
      return true;
    });
    function medir() {
      // Mientras se recogen conservan su forma, aunque el texto ya sea otro.
      if (estado === 'sale') return;
      const estilo = getComputedStyle(canvas);
      colores = [1, 2, 3].map(i => estilo.getPropertyValue(`--camino-${i}`).trim());
      junta = Math.max(1, apotema(f.offsetWidth, n) * .037);
      tramos = caminosPortada({
        ancho: canvas.clientWidth, alto: canvas.clientHeight, lados: n,
        figura: { x: f.offsetLeft + f.offsetWidth / 2, y: f.offsetTop + f.offsetHeight / 2, lado: f.offsetWidth },
        texto: { x: t.offsetLeft, ancho: t.clientWidth - parseFloat(getComputedStyle(t).paddingInlineEnd), alto: t.offsetHeight },
      });
      pendiente = true;
      reloj.pedir();
    }
    alternar = ver => {
      if (ver === (estado === 'dentro')) return;
      estado = ver ? 'dentro' : estado === 'fuera' ? 'fuera' : 'sale';
      if (ver) { crece = true; inicio = undefined; medir(); }
      else { salida = undefined; reloj.pedir(); }
    };
    const tema = new MutationObserver(medir);
    tema.observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme', 'data-daltonismo', 'data-estimulacion'] });
    const medida = new ResizeObserver(medir);
    for (const el of [canvas, f, t]) medida.observe(el);
    const preferencia = matchMedia('(prefers-reduced-motion: reduce)');
    preferencia.addEventListener('change', medir);
    window.addEventListener('focus', medir);
    window.addEventListener('blur', medir);
    medir();
    return () => {
      alternar = undefined;
      tema.disconnect();
      medida.disconnect();
      preferencia.removeEventListener('change', medir);
      window.removeEventListener('focus', medir);
      window.removeEventListener('blur', medir);
      reloj.destruir();
    };
  });
</script>

<canvas bind:this={canvas} aria-hidden="true"></canvas>

<style>
  canvas { position:absolute; inset:0; inline-size:100%; block-size:100%; pointer-events:none; }
</style>
