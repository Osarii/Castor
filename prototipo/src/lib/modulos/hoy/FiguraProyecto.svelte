<script lang="ts">
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { lienzoVisible } from '$lib/ui/movimiento/lienzoVisible';
  import { cambioLado, DURACION_ARMADO, DURACION_CAMBIO, esperaCambio, separarViga, vigasProyecto, type TonoLado } from './portadaHoyModelo';

  let { lados, tamano, viva = false, todas = false, entra = false, gruesa = false, cambia = false }: {
    lados: readonly TonoLado[];
    tamano?: number;
    /** La viga de la fase en curso late y la que falló parpadea. */
    viva?: boolean;
    /** Parpadea la figura entera. */
    todas?: boolean;
    /** Las vigas llegan una por una al aparecer. */
    entra?: boolean;
    gruesa?: boolean;
    /** Anima el lado de la fase que cambia de estado. */
    cambia?: boolean;
  } = $props();

  // El latido es lento y le alcanza con 30 cuadros; el armado usa todos los de la pantalla.
  const INTERVALO = 1000 / 30 - .5;
  // Al armarse, las vigas llegan desde afuera: el lienzo deja lugar para que no se corten.
  const HOLGURA = 1.3;
  let canvas: HTMLCanvasElement;
  const firma = $derived(lados.join(','));
  // Solo un cambio real vuelve a preparar el dibujo; una lectura nueva con lo mismo no corta la animación.
  const modo = $derived([viva, entra, gruesa, todas].map(Number).join(''));
  // Fuera del efecto: un cambio de fase no vuelve a armar la figura.
  let inicio: number | undefined;
  let previos: TonoLado[] | undefined;

  $effect(() => {
    const ctx = canvas.getContext('2d');
    if (!ctx) return;
    const tonos = firma.split(',') as TonoLado[];
    const [late, arma, gruesas, completa] = [...modo].map(v => v === '1');
    let colores: Record<TonoLado, string>;
    let pendiente = true, ultimo = -Infinity;
    // Si cambió la cantidad de fases es otra figura: no hay un lado que seguir.
    let origen = cambia && previos?.length === tonos.length && previos.some((t, i) => t !== tonos[i]) ? previos : undefined;
    const finCambio = origen ? DURACION_CAMBIO + Math.max(...origen.map((t, i) => t === tonos[i] ? 0 : esperaCambio(t))) : 0;
    let inicioCambio: number | undefined;
    previos = tonos;

    function pintar(ms: number | null, cambio?: number) {
      const lado = canvas.clientWidth;
      if (!lado || !ctx) return;
      const escala = Math.min(3, Math.max(2, window.devicePixelRatio || 1));
      const ancho = Math.round(lado * escala);
      if (canvas.width !== ancho) canvas.width = canvas.height = ancho;
      ctx.setTransform(escala, 0, 0, escala, 0, 0);
      ctx.clearRect(0, 0, lado, lado);
      const centro = lado / 2, util = arma ? lado / HOLGURA : lado, radio = util / 2 * Math.cos(Math.PI / tonos.length) * .94;
      ctx.lineWidth = Math.max(1, util * .016);
      ctx.lineJoin = 'round';
      for (const [i, { puntos: base, tono, alfa }] of vigasProyecto(tonos, ms, gruesas, completa).entries()) {
        const paso = origen && cambio !== undefined ? cambioLado(origen[i], tono, cambio) : undefined;
        const puntos = paso?.fuera ? separarViga(base, tonos.length, i, paso.fuera) : base;
        ctx.beginPath();
        for (const [i, [x, y]] of puntos.entries()) ctx[i ? 'lineTo' : 'moveTo'](centro + x * radio, centro + y * radio);
        ctx.closePath();
        // El contorno se recorta: deja ver el fondo en cualquier tema.
        ctx.globalCompositeOperation = 'destination-out';
        ctx.globalAlpha = 1;
        ctx.fill();
        ctx.globalCompositeOperation = 'source-over';
        if (paso && paso.mezcla < 1) {
          ctx.globalAlpha = 1;
          ctx.fillStyle = colores[origen![i]];
          ctx.fill();
        }
        ctx.globalAlpha = alfa * (paso?.mezcla ?? 1);
        ctx.fillStyle = colores[tono];
        ctx.fill();
        ctx.globalCompositeOperation = 'destination-out';
        ctx.globalAlpha = 1;
        ctx.stroke();
        ctx.globalCompositeOperation = 'source-over';
      }
    }

    const reloj = lienzoVisible(canvas, ahora => {
      const quieta = movimientoReducido() || !document.hasFocus();
      if (quieta) origen = undefined;
      if (quieta || !(late || arma || origen)) {
        if (pendiente) pintar(null);
        pendiente = false;
        // Ya se vio completa: al volver el foco no se arma otra vez.
        inicio ??= ahora - DURACION_ARMADO;
        return false;
      }
      const armando = arma && (inicio === undefined || ahora - inicio < DURACION_ARMADO);
      if (!pendiente && !armando && !origen && ahora - ultimo < INTERVALO) return true;
      ultimo = ahora;
      pendiente = false;
      if (arma) inicio ??= ahora;
      const ms = arma ? ahora - inicio! : ahora + DURACION_ARMADO;
      const armada = ms >= DURACION_ARMADO;
      if (origen) {
        inicioCambio ??= ahora;
        if (ahora - inicioCambio >= finCambio) origen = undefined;
      }
      pintar(armada && !late ? null : ms, origen && ahora - inicioCambio!);
      return late || !armada || !!origen;
    });
    function repintar() {
      const estilo = getComputedStyle(canvas);
      const leer = (nombre: string) => estilo.getPropertyValue(nombre).trim();
      colores = { lista: leer('--figura-lista'), curso: leer('--figura-curso'), atencion: leer('--figura-atencion'), pendiente: leer('--figura-pendiente') };
      pendiente = true;
      reloj.pedir();
    }
    const tema = new MutationObserver(repintar);
    tema.observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme', 'data-daltonismo', 'data-estimulacion'] });
    const medida = new ResizeObserver(repintar);
    medida.observe(canvas);
    const preferencia = matchMedia('(prefers-reduced-motion: reduce)');
    preferencia.addEventListener('change', repintar);
    window.addEventListener('focus', repintar);
    window.addEventListener('blur', repintar);
    repintar();
    return () => {
      tema.disconnect();
      medida.disconnect();
      preferencia.removeEventListener('change', repintar);
      window.removeEventListener('focus', repintar);
      window.removeEventListener('blur', repintar);
      reloj.destruir();
    };
  });
</script>

<canvas bind:this={canvas} class:holgado={entra} aria-hidden="true" style:inline-size={tamano ? `${tamano}px` : undefined}></canvas>

<style>
  canvas { display:block; inline-size:100%; aspect-ratio:1; flex:none; }
  .holgado { inline-size:130%; margin:-15%; pointer-events:none; }
</style>
