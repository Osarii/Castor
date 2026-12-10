<script lang="ts">
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { lienzoVisible } from '$lib/ui/movimiento/lienzoVisible';
  import { clearSpan, palabraEn, phaseAt, resolver, vuelo, type Timeline } from './dictadoModelo';
  import {
    centroMonticulo,
    clamp01,
    crearParticulasPalabra,
    envolventeMonticulo,
    estadoPalabra,
    formaMonticulo,
    puntoCurva,
    type Particula,
    type RectPalabra,
  } from './cajaDictadoModelo';

  let {
    timeline,
    nivel,
    palabras = [],
    variante = 'glyph',
    modo = 'placa',
    obtenerDestinos,
    alActualizarPalabra,
  }: {
    timeline: Timeline;
    nivel: () => number;
    palabras?: string[];
    variante?: 'glyph' | 'dots';
    modo?: 'placa' | 'caja';
    obtenerDestinos?: () => (RectPalabra | null)[];
    alActualizarPalabra?: (indice: number, opacidad: number, desplazamientoY: number) => void;
  } = $props();

  const glifosPlaca = ['.,:;~', '()/|1?', 'JUYXCLQ0', '*#%&8$BMW@'];
  const nivelesGlifo = [".:,;~-=+'", '()/|1?ijltfrxvnuczj', 'JUYXCLQ0Zmwqpdbkhao', '*#%&8$BMW@'];
  let lienzo: HTMLCanvasElement;
  const altoPlaca = 105;

  const ruido = (a: number, b: number, c: number) => {
    const s = Math.sin(a * 12.9898 + b * 78.233 + c * 37.719) * 43758.5453;
    return s - Math.floor(s);
  };

  function elegirGlifo(v: number) {
    const nivel = v < 0.12 ? nivelesGlifo[0] : v < 0.38 ? nivelesGlifo[1] : v < 0.62 ? nivelesGlifo[2] : nivelesGlifo[3];
    return nivel[(Math.random() * nivel.length) | 0];
  }

  $effect(() => {
    const t = timeline, lista = palabras, tipo = variante, enCaja = modo === 'caja';
    const ctx = lienzo.getContext('2d');
    if (!ctx) return;
    const preferencia = matchMedia('(prefers-reduced-motion: reduce)');
    let ancho = 0, alto = altoPlaca, nivelSuave = 0, inicio = 0, ultimoPaso = -1;
    let tinta = '', eco = '', estela = '', mono = '';
    let caracteres: string[] = [];
    let particulas: Particula[] = [];
    let lanzadas = 0;

    const posiciones = lista.map((palabra, i) => ({
      palabra, inicio: palabraEn(t, i), x: 0, y: 0, pagina: 0, orden: 0,
    }));
    const fin = (posiciones.at(-1)?.inicio ?? t.finGrabacion) + vuelo + resolver;
    const despeje = enCaja ? 360 : Math.min(clearSpan(lista.length), 600);
    const reloj = lienzoVisible(lienzo, dibujar);

    function ajustar() {
      const estilo = getComputedStyle(lienzo);
      const dpr = Math.min(window.devicePixelRatio || 1, 2);
      ancho = lienzo.clientWidth;
      alto = enCaja ? Math.max(110, lienzo.clientHeight) : altoPlaca;
      lienzo.width = Math.round(ancho * dpr);
      lienzo.height = Math.round(alto * dpr);
      ctx!.setTransform(dpr, 0, 0, dpr, 0, 0);
      tinta = estilo.getPropertyValue('--pri').trim() || estilo.color;
      eco = estilo.getPropertyValue('--txt').trim() || estilo.color;
      estela = estilo.getPropertyValue('--txt2').trim() || eco;
      mono = estilo.getPropertyValue('--mono').trim() || 'monospace';
      if (!enCaja && ctx) {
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
    tema.observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme', 'data-tema', 'data-estimulacion', 'data-daltonismo'] });
    preferencia.addEventListener('change', ajustar);

    function dibujarCaja(ahora: number, quieto: boolean) {
      if (!ctx || !ancho) return false;
      const fase = phaseAt(t, ahora);
      const recogiendo = fase === 'escuchando';
      const resolviendo = (fase === 'resolviendo' || (lista.length > 0 && ahora < fin + despeje)) && lista.length > 0;
      const mostrar = recogiendo || fase === 'transcribiendo' || resolviendo || particulas.length > 0;
      const intervalo = resolviendo || particulas.length > 0 ? 16 : 42;
      const paso = Math.floor(ahora / intervalo);
      if (paso === ultimoPaso) return mostrar && (!quieto || resolviendo);
      ultimoPaso = paso;

      ctx.clearRect(0, 0, ancho, alto);
      if (lista.length > 0 && alActualizarPalabra) {
        for (let i = 0; i < lista.length; i++) {
          const { opacidad, desplazamientoY } = estadoPalabra(ahora, palabraEn(t, i), quieto);
          alActualizarPalabra(i, opacidad, desplazamientoY);
        }
      }
      if (!mostrar) return false;

      const segundos = (ahora - t.inicio) / 1000;
      const objetivoNivel = recogiendo && !quieto
        ? Math.min(1, Math.sqrt(nivel()) * 2.6)
        : fase === 'resolviendo' && !quieto ? 0.55 : 0.14;
      nivelSuave += (objetivoNivel - nivelSuave) * 0.35;
      const env = envolventeMonticulo(fase, ahora, t, fin);
      const base = alto - 6;
      const c = centroMonticulo(ancho, segundos, quieto);

      if (env > 0.008) {
        const cw = 5.4;
        const rh = 7.8;
        const cols = Math.floor((ancho - 10) / cw);
        const x0 = (ancho - cols * cw) / 2;
        const filas = 12;
        if (caracteres.length !== cols * filas) caracteres = new Array(cols * filas).fill('');
        ctx.font = `500 8px ${mono}`;
        ctx.textAlign = 'center';
        ctx.textBaseline = 'middle';
        ctx.fillStyle = eco;

        for (let ci = 0; ci < cols; ci++) {
          const x = x0 + (ci + 0.5) * cw;
          const hp = env * 62 * formaMonticulo(x, ancho, segundos, quieto, nivelSuave);
          const suelo = env * Math.exp(-(((x - c) / Math.max(1, ancho * 0.33)) ** 8));
          for (let r = 0; r < filas; r++) {
            const yc = r * rh + rh / 2;
            const d = hp - yc;
            let lv = d > 0 ? clamp01(d / (30 * Math.max(0.45, env)) + 0.3) : -1;
            if (r === 0 && suelo > 0.2) lv = Math.max(lv, 0.18 + 0.3 * suelo);
            let alpha: number;
            const idx = ci * filas + r;
            if (lv < 0) {
              if (d < -14 || quieto || Math.abs(x - c) > ancho * 0.34) continue;
              const semilla = Math.sin(idx * 12.9898 + Math.floor(segundos * 9) * 78.233) * 43758.5453;
              if (semilla - Math.floor(semilla) > 0.1 * env) continue;
              lv = 0.05;
              alpha = 0.3 * env;
            } else {
              const n = quieto ? 0.7 : ruido(ci, r, Math.floor(segundos * 12));
              if (r > 0 && n < 0.1 * (1 - lv)) continue;
              lv = clamp01(lv * (0.75 + 0.4 * n));
              alpha = (0.2 + 0.8 * lv) * Math.min(1, env * 3);
            }
            if (!caracteres[idx] || (!quieto && Math.random() < 0.3)) caracteres[idx] = elegirGlifo(lv);
            ctx.globalAlpha = alpha;
            if (tipo === 'glyph') {
              ctx.fillText(caracteres[idx], x, base - yc + 2);
            } else {
              ctx.beginPath();
              ctx.arc(x, base - yc + 2, 0.5 + 1.5 * lv, 0, Math.PI * 2);
              ctx.fill();
            }
          }
        }
      }

      if (!quieto && lista.length > 0) {
        if (lanzadas < lista.length && ahora >= palabraEn(t, lanzadas)) {
          const destinos = obtenerDestinos?.() ?? [];
          while (lanzadas < lista.length && ahora >= palabraEn(t, lanzadas)) {
            const i = lanzadas++;
            const destino = destinos[i];
            if (!destino) continue;
            const origenY = base - env * 62 * formaMonticulo(c, ancho, segundos, false, nivelSuave) + 4;
            particulas.push(
              ...crearParticulasPalabra(i, palabraEn(t, i), destino, c, origenY, ancho, lista[i].length, tipo),
            );
          }
        }

        const activas: Particula[] = [];
        for (const p of particulas) {
          const edad = ahora - p.nacida;
          if (edad < 0) { activas.push(p); continue; }
          const u = edad / p.dur;
          if (u > 1.45) continue;
          activas.push(p);
          const desvanecer = u <= 1 ? 1 : 1 - (u - 1) / 0.45;
          const [x, y] = puntoCurva(p, Math.min(1, u));
          const jx = u > 1 ? (Math.random() - 0.5) * 1.6 : 0;
          const jy = u > 1 ? (Math.random() - 0.5) * 1.6 : 0;

          if (u > 0.04 && u < 1) {
            ctx.strokeStyle = estela;
            ctx.lineWidth = p.tamano * 0.7;
            ctx.lineCap = 'round';
            const tramos = 3;
            for (let s = 0; s < tramos; s++) {
              const u0 = Math.max(0, u - 0.09 * ((tramos - s) / tramos));
              const u1 = Math.max(0, u - 0.09 * ((tramos - s - 1) / tramos));
              const [ax, ay] = puntoCurva(p, u0);
              const [bx, by] = puntoCurva(p, u1);
              ctx.globalAlpha = (0.1 + 0.14 * s) * desvanecer;
              ctx.beginPath();
              ctx.moveTo(ax, ay);
              ctx.lineTo(bx, by);
              ctx.stroke();
            }
          }

          ctx.fillStyle = eco;
          ctx.globalAlpha = 0.92 * desvanecer;
          if (tipo === 'glyph') {
            ctx.fillRect(x + jx - p.tamano / 2, y + jy - p.tamano / 2, p.tamano, p.tamano);
          } else {
            ctx.beginPath();
            ctx.arc(x + jx, y + jy, p.tamano, 0, Math.PI * 2);
            ctx.fill();
          }
        }
        particulas = activas;
      }

      ctx.globalAlpha = 1;
      return mostrar && (!quieto || resolviendo);
    }

    function dibujar() {
      const ahora = performance.now(), quieto = movimientoReducido();
      if (enCaja) return dibujarCaja(ahora, quieto);
      if (!ctx || !ancho) return false;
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
      nivelSuave += ((recogiendo && !quieto ? Math.min(1, Math.sqrt(nivel()) * 2.6) : 0) - nivelSuave) * 0.45;
      const centro = ancho * (0.52 + (recogiendo && !quieto ? 0.035 * Math.sin(segundos * 0.9) * nivelSuave : 0));
      ctx.font = '11px ' + mono;
      ctx.textAlign = 'center';
      ctx.fillStyle = tinta;
      const base = 91;
      const altura = quieto ? 12 : 12 + 60 * nivelSuave;
      for (let x = 10, columna = 0; x < ancho - 5; x += 10, columna++) {
        const dx = Math.abs(x - centro);
        const flanco = Math.max(0, 1 - dx / (0.33 * ancho)) ** 1.15;
        const pico = Math.exp(-((dx / (0.15 * ancho)) ** 2));
        const secundaria = Math.exp(-(((x - centro + ancho * (0.16 + 0.04 * Math.sin(segundos))) / (0.15 * ancho)) ** 2));
        const cima = altura * (0.62 * flanco + 0.3 * pico + 0.08 * secundaria);
        for (let y = 0, fila = 0; y <= cima; y += 10, fila++) {
          const peso = Math.min(3, Math.floor((1 - y / Math.max(1, cima)) * 2.5 + nivelSuave));
          const alfabeto = glifosPlaca[peso];
          const semilla = columna * 31 + fila * 17 + (recogiendo && !quieto ? paso : 0) * 13;
          ctx.globalAlpha = 0.38 + peso * 0.18;
          if (tipo === 'glyph') ctx.fillText(alfabeto[semilla % alfabeto.length], x, base - y);
          else {
            ctx.beginPath();
            ctx.arc(x, base - y, 1 + peso * 0.45, 0, Math.PI * 2);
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
          if (avance < 0.94) {
            ctx.globalAlpha = 0.13;
            ctx.fillText(p.palabra, x - (p.x - centro) * 0.08, y + 5, ancho - 20);
          }
          ctx.globalAlpha = (0.26 + 0.74 * avance) * Math.max(0, 1 - limpiar);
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

<canvas aria-hidden="true" class:caja={modo === 'caja'} bind:this={lienzo} height={altoPlaca}></canvas>

<style>
  canvas { display:block; width:100%; height:105px; pointer-events:none; }
  canvas.caja { height:100%; }
</style>
