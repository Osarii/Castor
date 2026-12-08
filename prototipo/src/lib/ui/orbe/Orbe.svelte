<script lang="ts">
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { cancelar, desde } from '$lib/ui/movimiento';
  import { lienzoVisible } from '$lib/ui/movimiento/lienzoVisible';
  import { aspectoDe, prepararOrbe, reloj as relojAspecto } from './puntos';
  import { estilosOrbe, type EstadoOrbe } from './orbeModelo';

  let { estado = 'reposo', tamano = 32, decorativo = false, fijo = false }: {
    estado?: EstadoOrbe; tamano?: number; decorativo?: boolean; fijo?: boolean;
  } = $props();
  let canvas: HTMLCanvasElement;
  let anterior: HTMLCanvasElement;
  let sonda: HTMLSpanElement;
  const estilo = $derived(estilosOrbe[estado]);
  let animacionAnterior: string | undefined;

  $effect(() => {
    const config = estilo;
    const aspecto = aspectoDe(config.forma, config.variante);
    const orbe = prepararOrbe(aspecto, tamano);
    const clave = `${aspecto}@${config.velocidad}`;
    const fijoActual = fijo;
    const ctx = canvas.getContext('2d');
    const previo = anterior.getContext('2d');
    if (!ctx || !previo) return;
    const ancho = Math.round(tamano * Math.min(window.devicePixelRatio || 1, 2));
    const escala = ancho / tamano;
    if (canvas.width !== ancho || canvas.height !== ancho) {
      canvas.width = canvas.height = anterior.width = anterior.height = ancho;
      animacionAnterior = undefined;
    }
    ctx.setTransform(escala, 0, 0, escala, 0, 0);

    let tiempo = 0, instante = 0, ultimaPintura = -Infinity;
    let repintar = true, ultimoT = 0;
    let tinte = { r: 0, g: 0, b: 0 };
    const color = document.createElement('canvas').getContext('2d', { willReadFrequently: true });
    let cruce = animacionAnterior !== undefined && animacionAnterior !== aspecto;
    function colores() {
      if (color) {
        color.fillStyle = getComputedStyle(sonda).color;
        color.clearRect(0, 0, 1, 1);
        color.fillRect(0, 0, 1, 1);
        const bytes = color.getImageData(0, 0, 1, 1).data;
        const hex = (bytes[0] << 16) | (bytes[1] << 8) | bytes[2];
        tinte = { r: hex >> 16, g: (hex >> 8) & 255, b: hex & 255 };
      }
      repintar = true;
      reloj.pedir();
    }

    const reloj = lienzoVisible(canvas, () => {
      const ahora = performance.now();
      const quieto = fijoActual || movimientoReducido() || tiempo >= config.limite;
      if (cruce && !movimientoReducido()) {
        previo.clearRect(0, 0, ancho, ancho);
        previo.drawImage(canvas, 0, 0);
        desde(anterior, { opacidad: 1 }, { dur: .2 });
      }
      cruce = false;
      if (repintar || (!quieto && ahora - ultimaPintura >= 16)) {
        if (!quieto && instante) tiempo += Math.min((ahora - instante) / 1000, .1);
        instante = ultimaPintura = ahora;
        // Los orbes iguales comparten reloj y van en fase; quieto, se queda en su cuadro.
        const t = quieto ? ultimoT : (ultimoT = relojAspecto(clave, ahora, config.velocidad));
        ctx.clearRect(0, 0, tamano, tamano);
        for (const p of orbe.cuadro(t)) {
          if (p.a < .005) continue;
          ctx.fillStyle = `rgba(${tinte.r},${tinte.g},${tinte.b},${p.a.toFixed(3)})`;
          ctx.beginPath();
          ctx.arc(p.x, p.y, p.r, 0, Math.PI * 2);
          ctx.fill();
        }
        animacionAnterior = aspecto;
        repintar = false;
      }
      return !quieto;
    });
    const preferencia = matchMedia('(prefers-reduced-motion: reduce)');
    const observador = new MutationObserver(colores);
    observador.observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme', 'data-daltonismo', 'data-estimulacion'] });
    preferencia.addEventListener('change', colores);
    colores();
    return () => {
      observador.disconnect();
      preferencia.removeEventListener('change', colores);
      reloj.destruir();
      cancelar(anterior);
      previo.clearRect(0, 0, ancho, ancho);
    };
  });
</script>

<span class="orbe" role={decorativo ? undefined : 'img'} aria-hidden={decorativo || undefined}
  aria-label={decorativo ? undefined : estilo.etiqueta} style:--tamano-orbe={tamano + 'px'}>
  <canvas bind:this={canvas} aria-hidden="true"></canvas>
  <canvas bind:this={anterior} class="anterior" aria-hidden="true"></canvas>
  <span bind:this={sonda} class="sonda" style:color={'var(' + estilo.tono + ')'} aria-hidden="true"></span>
</span>

<style>
  .orbe { display:inline-grid; position:relative; flex:none; inline-size:var(--tamano-orbe); block-size:var(--tamano-orbe); }
  canvas { grid-area:1/1; inline-size:100%; block-size:100%; }
  .anterior { pointer-events:none; opacity:0; }
  .sonda { position:absolute; visibility:hidden; }
</style>
