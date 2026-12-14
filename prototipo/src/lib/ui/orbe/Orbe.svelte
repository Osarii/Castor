<script lang="ts">
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { desde, fotogramas } from '$lib/ui/movimiento';
  import { lienzoVisible } from '$lib/ui/movimiento/lienzoVisible';
  import { cuadrosOrbe } from './cuadrosOrbe';
  import { aspectoDe, prepararOrbe, reloj as relojAspecto } from './puntos';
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
    const activo = actual !== 'reposo' && actual !== 'error' && actual !== 'listo';
    const fps = fpsOrbe(actual);
    const aspecto = aspectoDe(config.forma, config.variante);
    const orbe = prepararOrbe(aspecto, tamano, { densidad: tamano >= 28 ? 1.15 : 1 });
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

    const centro = tamano / 2;
    let ultimoT = 0, tinte = '';
    let halo: CanvasGradient | undefined;
    function colores() {
      tinte = getComputedStyle(sonda).color;
      if (tinte && typeof ctx?.createRadialGradient === 'function') {
        const grad = ctx.createRadialGradient(centro, centro, centro * .08, centro, centro, centro * .98);
        grad.addColorStop(0, tinte);
        grad.addColorStop(1, 'transparent');
        halo = grad;
      } else {
        halo = undefined;
      }
      cuadros.invalidar();
      reloj.pedir();
    }

    const cuadros = cuadrosOrbe(config.limite, (ahora, quieto) => {
      // Los orbes iguales comparten reloj. En reposo conservan su último cuadro.
      if (!quieto) ultimoT = relojAspecto(clave, ahora, config.velocidad);
      ctx.clearRect(0, 0, tamano, tamano);
      const onda = activo && !quieto ? Math.sin(ultimoT * .0024) : 0;
      const pulso = .5 + .5 * onda;
      if (halo) {
        ctx.globalAlpha = actual === 'error' ? .14 : activo ? .12 + .1 * pulso : .08;
        ctx.fillStyle = halo;
        ctx.beginPath();
        ctx.arc(centro, centro, centro * (.92 + .06 * pulso), 0, Math.PI * 2);
        ctx.fill();
      }
      const respiro = activo && !quieto ? 1 + .035 * onda : 1;
      ctx.fillStyle = tinte;
      for (const p of orbe.cuadro(ultimoT)) {
        if (p.a < .005) continue;
        const x = respiro === 1 ? p.x : centro + (p.x - centro) * respiro;
        const y = respiro === 1 ? p.y : centro + (p.y - centro) * respiro;
        ctx.globalAlpha = p.a;
        ctx.beginPath();
        ctx.arc(x, y, p.r, 0, Math.PI * 2);
        ctx.fill();
      }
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
