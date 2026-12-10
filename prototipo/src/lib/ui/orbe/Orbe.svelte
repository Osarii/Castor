<script lang="ts">
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { lienzoVisible } from '$lib/ui/movimiento/lienzoVisible';
  import { cuadrosOrbe } from './cuadrosOrbe';
  import { aspectoDe, prepararOrbe, reloj as relojAspecto } from './puntos';
  import { estilosOrbe, fpsOrbe, type EstadoOrbe } from './orbeModelo';

  let { estado = 'reposo', tamano = 32, decorativo = false, fijo = false }: {
    estado?: EstadoOrbe; tamano?: number; decorativo?: boolean; fijo?: boolean;
  } = $props();
  let canvas: HTMLCanvasElement;
  let sonda: HTMLSpanElement;
  const estilo = $derived(estilosOrbe[estado]);

  $effect(() => {
    const config = estilo;
    const fps = fpsOrbe(estado);
    const aspecto = aspectoDe(config.forma, config.variante);
    const orbe = prepararOrbe(aspecto, tamano);
    const clave = `${aspecto}@${config.velocidad}`;
    const fijoActual = fijo;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;
    const ancho = Math.round(tamano * Math.min(window.devicePixelRatio || 1, 2));
    const escala = ancho / tamano;
    if (canvas.width !== ancho || canvas.height !== ancho) {
      canvas.width = canvas.height = ancho;
    }
    ctx.setTransform(escala, 0, 0, escala, 0, 0);

    let ultimoT = 0, tinte = '';
    function colores() {
      tinte = getComputedStyle(sonda).color;
      cuadros.invalidar();
      reloj.pedir();
    }

    const cuadros = cuadrosOrbe(config.limite, (ahora, quieto) => {
      // Los orbes iguales comparten reloj. En reposo conservan su último cuadro.
      if (!quieto) ultimoT = relojAspecto(clave, ahora, config.velocidad);
      ctx.clearRect(0, 0, tamano, tamano);
      ctx.fillStyle = tinte;
      for (const p of orbe.cuadro(ultimoT)) {
        if (p.a < .005) continue;
        ctx.globalAlpha = p.a;
        ctx.beginPath();
        ctx.arc(p.x, p.y, p.r, 0, Math.PI * 2);
        ctx.fill();
      }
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

<span class="orbe" role={decorativo ? undefined : 'img'} aria-hidden={decorativo || undefined}
  aria-label={decorativo ? undefined : estilo.etiqueta} style:--tamano-orbe={tamano + 'px'}>
  <canvas bind:this={canvas} aria-hidden="true"></canvas>
  <span bind:this={sonda} class="sonda" style:color={'var(' + estilo.tono + ')'} aria-hidden="true"></span>
</span>

<style>
  .orbe { display:inline-grid; position:relative; flex:none; inline-size:var(--tamano-orbe); block-size:var(--tamano-orbe); }
  canvas { grid-area:1/1; inline-size:100%; block-size:100%; }
  .sonda { position:absolute; visibility:hidden; }
</style>
