<script lang="ts">
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { desde, fotogramas } from '$lib/ui/movimiento';
  import { lienzoVisible } from '$lib/ui/movimiento/lienzoVisible';
  import { cuadrosOrbe } from './cuadrosOrbe';
  import { encima, interiorPara, reloj as relojFigura, vigasDe } from './figura';
  import { estilosOrbe, fpsOrbe, type EstadoOrbe } from './orbeModelo';

  let { estado = 'reposo', tamano = 32, decorativo = false, fijo = false }: {
    estado?: EstadoOrbe; tamano?: number; decorativo?: boolean; fijo?: boolean;
  } = $props();
  let contenedor: HTMLSpanElement;
  let canvas: HTMLCanvasElement;
  let sonda: HTMLSpanElement;
  const estilo = $derived(estilosOrbe[estado]);
  let estadoAnterior: EstadoOrbe | undefined;

  $effect(() => {
    const actual = estado;
    const previo = estadoAnterior;
    estadoAnterior = actual;
    if (!previo || previo === actual || !contenedor || fijo) return;
    const pulso = movimientoReducido()
      ? desde(contenedor, { opacidad: .65 }, { dur: .14, fundirReducido: true })
      : fotogramas(contenedor, [
          { transform: 'scale(.9)', opacity: .58 },
          { transform: 'scale(1.055)', opacity: 1 },
          { transform: 'scale(1)', opacity: 1 },
        ], .32, 'resorte.suave');
    return () => pulso.matar();
  });

  $effect(() => {
    const config = estilo;
    const actual = estado;
    const fps = fpsOrbe(actual);
    const clave = `${config.gesto}@${config.velocidad}`;
    const fijoActual = fijo;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;
    const ancho = Math.round(tamano * Math.min(window.devicePixelRatio || 1, 2));
    const escala = ancho / tamano;
    if (canvas.width !== ancho || canvas.height !== ancho) {
      canvas.width = canvas.height = ancho;
    }
    ctx.setTransform(escala, 0, 0, escala, 0, 0);

    const centro = tamano / 2;
    // Los vértices llegan a 1/cos(30°) y los gestos separan las vigas: deja aire para ambos.
    const radio = centro * .78;
    const separacion = Math.max(.9, tamano * .02);
    let inicio: number | undefined;
    let ultimoT = config.gesto === 'armar' ? 10_000 : 0, tinte = '';
    function colores() {
      tinte = getComputedStyle(sonda).color;
      cuadros.invalidar();
      reloj.pedir();
    }

    const cuadros = cuadrosOrbe(config.limite, (ahora, quieto) => {
      // Las figuras con el mismo gesto comparten reloj; armarse empieza de nuevo cada vez.
      if (!quieto) {
        if (config.gesto === 'armar') ultimoT = ahora - (inicio ??= ahora);
        else ultimoT = relojFigura(clave, ahora, config.velocidad);
      }
      ctx.clearRect(0, 0, tamano, tamano);
      ctx.fillStyle = tinte;
      ctx.strokeStyle = tinte;
      ctx.lineWidth = encima(config.gesto) ? separacion * 2 : separacion * 1.4;
      ctx.lineJoin = 'round';
      const trazar = (puntos: [number, number][]) => {
        ctx.beginPath();
        puntos.forEach(([x, y], i) => i ? ctx.lineTo(centro + x * radio, centro + y * radio) : ctx.moveTo(centro + x * radio, centro + y * radio));
        ctx.closePath();
      };
      const vigas = vigasDe(config.gesto, ultimoT, interiorPara(tamano));
      // Las juntas se recortan y dejan ver el fondo en cualquier tema. Si las vigas se enciman,
      // cada una recorta su contorno sobre las anteriores; si no, se recortan todas al final.
      const encimadas = encima(config.gesto);
      const borrar = (relleno: boolean) => {
        ctx.globalAlpha = 1;
        ctx.globalCompositeOperation = 'destination-out';
        if (relleno) ctx.fill();
        ctx.stroke();
        ctx.globalCompositeOperation = 'source-over';
      };
      for (const { puntos, alfa } of vigas) {
        trazar(puntos);
        if (encimadas) borrar(true);
        ctx.globalAlpha = alfa;
        ctx.fill();
      }
      if (!encimadas) for (const { puntos } of vigas) { trazar(puntos); borrar(false); }
      ctx.globalAlpha = 1;
    }, fps);
    const reloj = lienzoVisible(canvas, ahora => cuadros.cuadro(ahora, fijoActual || movimientoReducido()), true);
    const preferencia = matchMedia('(prefers-reduced-motion: reduce)');
    const observador = new MutationObserver(colores);
    observador.observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme', 'data-daltonismo', 'data-estimulacion'] });
    preferencia.addEventListener('change', colores);
    colores();
    return () => {
      observador.disconnect();
      preferencia.removeEventListener('change', colores);
      reloj.destruir();
    };
  });
</script>

<span class="orbe" bind:this={contenedor} role={decorativo ? undefined : 'img'} aria-hidden={decorativo || undefined}
  aria-label={decorativo ? undefined : estilo.etiqueta} style:--tamano-orbe={tamano + 'px'}>
  <canvas bind:this={canvas} aria-hidden="true"></canvas>
  <span bind:this={sonda} class="sonda" style:color={'var(' + estilo.tono + ')'} aria-hidden="true"></span>
</span>

<style>
  .orbe { display:inline-grid; position:relative; flex:none; inline-size:var(--tamano-orbe); block-size:var(--tamano-orbe); }
  canvas { grid-area:1/1; inline-size:100%; block-size:100%; }
  .sonda { position:absolute; visibility:hidden; }
</style>
