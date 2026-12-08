<script lang="ts">
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { lienzoVisible } from '$lib/ui/movimiento/lienzoVisible';
  import { clearSpan, palabraEn, phaseAt, resolver, vuelo, type Timeline } from './dictadoModelo';

  let { timeline, nivel, palabras = [], variante = 'glyph' }: {
    timeline: Timeline; nivel: () => number; palabras?: string[]; variante?: 'glyph' | 'dots';
  } = $props();

  const glifos = ['.,:;~', '()/|1?', 'JUYXCLQ0', '*#%&8$BMW@'];
  let lienzo: HTMLCanvasElement;
  const alto = 105;

  $effect(() => {
    const t = timeline, lista = palabras, tipo = variante;
    const ctx = lienzo.getContext('2d');
    if (!ctx) return;
    const preferencia = matchMedia('(prefers-reduced-motion: reduce)');
    let ancho = 0, nivelSuave = 0, inicio = 0, ultimoPaso = -1;
    let tinta = '', eco = '', mono = '';
    const posiciones = lista.map((palabra, i) => ({
      palabra, inicio: palabraEn(t, i), x: 0, y: 0, pagina: 0, orden: 0,
    }));
    const fin = (posiciones.at(-1)?.inicio ?? 0) + vuelo + resolver;
    const despeje = Math.min(clearSpan(lista.length), 600);
    const reloj = lienzoVisible(lienzo, dibujar);

    function ajustar() {
      const estilo = getComputedStyle(lienzo);
      const dpr = Math.min(window.devicePixelRatio || 1, 2);
      ancho = lienzo.clientWidth;
      lienzo.width = Math.round(ancho * dpr);
      lienzo.height = Math.round(alto * dpr);
      ctx!.setTransform(dpr, 0, 0, dpr, 0, 0);
      tinta = estilo.getPropertyValue('--pri').trim();
      eco = estilo.getPropertyValue('--txt').trim();
      mono = estilo.getPropertyValue('--mono').trim() || 'monospace';
      if (ctx) {
        ctx.font = '11px ' + mono;
        let margen = 10, fila = 0, pagina = 0, orden = 0;
        for (const p of posiciones) {
          const largo = Math.min(ancho - 20, ctx.measureText(p.palabra).width);
          if (margen > 10 && margen + largo > ancho - 10) {
            margen = 10;
            fila++;
            if (fila === 3) { fila = 0; pagina++; orden = 0; }
          }
          p.x = margen + largo / 2; p.y = 22 + fila * 17; p.pagina = pagina; p.orden = orden++;
          margen += largo + 8;
        }
      }
      ultimoPaso = -1;
      reloj.pedir();
    }
    const tamano = new ResizeObserver(ajustar);
    tamano.observe(lienzo);
    const tema = new MutationObserver(ajustar);
    tema.observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme', 'data-estimulacion', 'data-daltonismo'] });
    preferencia.addEventListener('change', ajustar);

    function dibujar() {
      if (!ctx || !ancho) return false;
      const ahora = performance.now(), quieto = movimientoReducido();
      const fase = phaseAt(t, ahora);
      const recogiendo = fase === 'escuchando';
      const resolviendo = (fase === 'resolviendo' || ahora < fin + despeje) && lista.length > 0 && !quieto;
      const mostrar = recogiendo || fase === 'transcribiendo' || resolviendo;
      const paso = Math.floor(ahora / (resolviendo ? 32 : 83));
      if (paso === ultimoPaso) return mostrar && !quieto;
      ultimoPaso = paso;
      ctx.clearRect(0, 0, ancho, alto);
      if (!mostrar) return false;

      const segundos = (ahora - t.inicio) / 1000;
      nivelSuave += ((recogiendo && !quieto ? Math.min(1, Math.sqrt(nivel()) * 2.6) : 0) - nivelSuave) * .45;
      const centro = ancho * (.52 + (recogiendo && !quieto ? .035 * Math.sin(segundos * .9) * nivelSuave : 0));
      ctx.font = '11px ' + mono;
      ctx.textAlign = 'center';
      ctx.fillStyle = tinta;
      const base = 91;
      const altura = quieto ? 12 : 12 + 60 * nivelSuave;
      for (let x = 10, columna = 0; x < ancho - 5; x += 10, columna++) {
        const dx = Math.abs(x - centro);
        const flanco = Math.max(0, 1 - dx / (.33 * ancho)) ** 1.15;
        const pico = Math.exp(-((dx / (.15 * ancho)) ** 2));
        const secundaria = Math.exp(-(((x - centro + ancho * (.16 + .04 * Math.sin(segundos))) / (.15 * ancho)) ** 2));
        const cima = altura * (.62 * flanco + .3 * pico + .08 * secundaria);
        for (let y = 0, fila = 0; y <= cima; y += 10, fila++) {
          const peso = Math.min(3, Math.floor((1 - y / Math.max(1, cima)) * 2.5 + nivelSuave));
          const alfabeto = glifos[peso];
          const semilla = columna * 31 + fila * 17 + (recogiendo && !quieto ? paso : 0) * 13;
          ctx.globalAlpha = .38 + peso * .18;
          if (tipo === 'glyph') ctx.fillText(alfabeto[semilla % alfabeto.length], x, base - y);
          else {
            ctx.beginPath();
            ctx.arc(x, base - y, 1 + peso * .45, 0, Math.PI * 2);
            ctx.fill();
          }
        }
      }
      if (resolviendo) {
        ctx.fillStyle = eco;
        while (inicio + 1 < posiciones.length && ahora >= posiciones[inicio + 1].inicio) inicio++;
        const pagina = posiciones[inicio].pagina;
        let primero = inicio;
        while (primero > 0 && posiciones[primero - 1].pagina === pagina) primero--;
        for (let i = primero; i <= inicio && posiciones[i].inicio <= ahora; i++) {
          const p = posiciones[i];
          const avance = 1 - (1 - Math.min(1, (ahora - p.inicio) / vuelo)) ** 3;
          const x = centro + (p.x - centro) * avance;
          const y = base + (p.y - base) * avance - 42 * avance * (1 - avance);
          const limpiar = Math.max(0, ahora - fin - Math.min(p.orden * 20, 200)) / 400;
          if (avance < .94) {
            ctx.globalAlpha = .13;
            ctx.fillText(p.palabra, x - (p.x - centro) * .08, y + 5, ancho - 20);
          }
          ctx.globalAlpha = (.26 + .74 * avance) * Math.max(0, 1 - limpiar);
          ctx.fillText(p.palabra, x, y, ancho - 20);
        }
      }
      ctx.globalAlpha = 1;
      return mostrar && !quieto;
    }
    ajustar();
    return () => {
      tamano.disconnect();
      tema.disconnect();
      preferencia.removeEventListener('change', ajustar);
      reloj.destruir();
    };
  });
</script>

<canvas aria-hidden="true" bind:this={lienzo} height={alto}></canvas>

<style>
  canvas { display:block; width:100%; height:105px; pointer-events:none; }
</style>
