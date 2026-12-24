<script lang="ts">
  import { untrack } from 'svelte';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { lienzoVisible } from '$lib/ui/movimiento/lienzoVisible';
  import { carasAngulo, carasCubos, carasEco, carasTunel, DURACION_ANGULO, hueco, nivelesEco, presentar, type Cara, type Ilusion } from './ilusionesModelo';
  import { cambioLado, DURACION_ARMADO, DURACION_CAMBIO, esperaCambio, medidasViga, separarViga, vigasProyecto, type TonoLado } from './portadaHoyModelo';

  let { lados, tamano, viva = false, todas = false, entra = false, gruesa = false, cambia = false, centro = false, presenta, ilusion }: {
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
    /** Lleva un número o una letra en el centro: adentro no se dibuja nada. */
    centro?: boolean;
    /** Con `entra`, la primera vez que se abre esto la figura llega desde otro ángulo. */
    presenta?: string;
    /** Lo que pasa dentro de la figura grande mientras un agente trabaja. Las chicas que laten llevan el túnel. */
    ilusion?: Ilusion;
  } = $props();

  // El latido es lento y le alcanza con 30 cuadros; el armado usa todos los de la pantalla.
  const INTERVALO = 1000 / 30 - .5;
  // Al armarse, las vigas llegan desde afuera: el lienzo deja lugar para que no se corten.
  const HOLGURA = 1.3;
  let canvas: HTMLCanvasElement;
  const firma = $derived(lados.join(','));
  // Solo un cambio real vuelve a preparar el dibujo; una lectura nueva con lo mismo no corta la animación.
  const modo = $derived([viva, entra, gruesa, todas, centro].map(Number).join(''));
  // Fuera del efecto: un cambio de fase no vuelve a armar la figura.
  let inicio: number | undefined;
  let previos: TonoLado[] | undefined;
  // La ilusión guarda su tiempo: sin foco queda donde iba y sigue desde ahí.
  let tiempo = 700, marca: number | undefined;
  // Desde qué ángulo llega se decide una sola vez, al montar.
  const angulo = untrack(() => entra && presentar(presenta));
  const duraEntrada = angulo ? DURACION_ANGULO : DURACION_ARMADO;

  $effect(() => {
    const ctx = canvas.getContext('2d');
    if (!ctx) return;
    const tonos = firma.split(',') as TonoLado[];
    const [late, arma, gruesas, completa, libre] = [...modo].map(v => v === '1');
    let colores: Record<TonoLado, string>, fondo: string;
    const dentro = libre ? undefined : ilusion ?? (late && (tamano ?? 99) < 60 && tonos.includes('curso') ? 'tunel' : undefined);
    const medidas = medidasViga(gruesas);
    // Lo de adentro sale después de armarse la figura.
    const cola = libre && !dentro ? 0 : 500;
    let pendiente = true, ultimo = -Infinity;
    // Si cambió la cantidad de fases es otra figura: no hay un lado que seguir.
    let origen = cambia && previos?.length === tonos.length && previos.some((t, i) => t !== tonos[i]) ? previos : undefined;
    const finCambio = origen ? DURACION_CAMBIO + Math.max(...origen.map((t, i) => t === tonos[i] ? 0 : esperaCambio(t))) : 0;
    let inicioCambio: number | undefined;
    previos = tonos;

    function pintar(ms: number | null, cambio?: number, adentro = 1) {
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
      const via = (puntos: readonly (readonly [number, number])[]) => {
        ctx.beginPath();
        for (const [i, [x, y]] of puntos.entries()) ctx[i ? 'lineTo' : 'moveTo'](centro + x * radio, centro + y * radio);
        ctx.closePath();
      };
      const caras = (lista: Cara[], alfa = 1) => {
        const borde = ctx.lineWidth;
        for (const c of lista) {
          if (c.alfa * alfa <= 0) continue;
          via(c.puntos);
          ctx.globalAlpha = c.alfa * alfa;
          ctx.globalCompositeOperation = 'destination-out';
          ctx.fill();
          ctx.globalCompositeOperation = 'source-over';
          ctx.fillStyle = colores[c.tono];
          ctx.fill();
          if (c.sombra) {
            ctx.globalAlpha = c.alfa * alfa * c.sombra;
            ctx.fillStyle = fondo;
            ctx.fill();
          }
          if (!c.orla) continue;
          // El corte entre piezas deja ver el fondo, igual que en la figura quieta.
          ctx.globalCompositeOperation = 'destination-out';
          ctx.globalAlpha = c.alfa * alfa;
          ctx.lineWidth = Math.max(.6, borde * c.orla);
          ctx.stroke();
          ctx.globalCompositeOperation = 'source-over';
        }
        ctx.lineWidth = borde;
        ctx.globalAlpha = 1;
      };
      const llegando = arma && ms !== null && ms < duraEntrada;
      if (angulo && llegando) return caras(carasAngulo(tonos, ms));
      // Dentro de la figura no empieza nada hasta que termina de llegar.
      const aparece = !dentro || llegando ? 0 : ms === null || !arma ? 1 : Math.min(1, (ms - duraEntrada) / 500);
      if (dentro === 'tunel' && arma && aparece) return caras(carasTunel(tonos, tiempo));
      const vigas = vigasProyecto(tonos, angulo && ms !== null ? ms + DURACION_ARMADO : ms, gruesas, completa);
      const pasos = tonos.map((tono, i) => origen && cambio !== undefined ? cambioLado(origen[i], tono, cambio) : undefined);
      if (dentro && aparece) {
        ctx.save();
        via(hueco(tonos.length, medidas[1]));
        ctx.clip();
        // Sin lugar alrededor, el túnel corre solo por el hueco y el marco sigue mostrando las fases.
        caras(dentro === 'cubos' ? carasCubos(tiempo) : carasTunel(tonos, tiempo), aparece);
        ctx.restore();
      } else if (!dentro && !libre && !llegando) {
        const eco = tonos.map((tono, i) => pasos[i] && pasos[i].mezcla < .5 ? origen![i] : tono);
        caras(carasEco(eco, nivelesEco(util), medidas, vigas.map(v => v.alfa)), adentro);
      }
      for (const [i, { puntos: base, tono, alfa }] of vigas.entries()) {
        const paso = pasos[i];
        const puntos = paso?.fuera ? separarViga(base, tonos.length, i, paso.fuera) : base;
        via(puntos);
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
      if (quieta || !(late || arma || origen || dentro)) {
        if (pendiente) pintar(null);
        pendiente = false;
        // Ya se vio completa: al volver el foco no se arma otra vez.
        inicio ??= ahora - duraEntrada - 500;
        marca = undefined;
        return false;
      }
      const armando = arma && (inicio === undefined || ahora - inicio < duraEntrada + cola);
      if (!pendiente && !armando && !origen && !dentro && ahora - ultimo < INTERVALO) return true;
      ultimo = ahora;
      pendiente = false;
      if (dentro) tiempo += Math.min(100, ahora - (marca ?? ahora));
      marca = ahora;
      if (arma) inicio ??= ahora;
      const ms = arma ? ahora - inicio! : ahora + DURACION_ARMADO;
      const armada = ms >= duraEntrada;
      if (origen) {
        inicioCambio ??= ahora;
        if (ahora - inicioCambio >= finCambio) origen = undefined;
      }
      const adentro = arma ? Math.min(1, Math.max(0, (ms - duraEntrada) / 500)) : 1;
      pintar(armada && !late ? null : ms, origen && ahora - inicioCambio!, adentro);
      return late || !armada || adentro < 1 || !!origen || !!dentro;
    });
    function repintar() {
      const estilo = getComputedStyle(canvas);
      const leer = (nombre: string) => estilo.getPropertyValue(nombre).trim();
      colores = { lista: leer('--figura-lista'), curso: leer('--figura-curso'), atencion: leer('--figura-atencion'), pendiente: leer('--figura-pendiente') };
      fondo = leer('--hoy-fondo');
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
