<script lang="ts">
  import { lienzoVisible } from './movimiento/lienzoVisible';
  import { generarCuadrosTetris, generarCuadrosTetrisProgreso, type CuadrosTetris } from './movimiento/tetrisModelo';

  interface Props {
    columnas?: number;
    filas?: number;
    tamanoCelda?: number;
    espacio?: number;
    velocidad?: number;
    activo?: boolean;
    /** Porcentaje de avance (0..100). Si se pasa, el tablero se llena acorde al %. */
    progreso?: number;
    etiqueta?: string;
  }

  let {
    columnas = 8,
    filas = 14,
    tamanoCelda = 4,
    espacio = 1.5,
    velocidad = 55,
    activo = true,
    progreso,
    etiqueta = 'Fase en curso',
  }: Props = $props();

  const w = $derived(Math.max(4, Math.round(columnas)));
  const h = $derived(Math.max(6, Math.round(filas)));

  let rejilla: HTMLDivElement | undefined;

  $effect(() => {
    if (!rejilla) return;
    const ancho = w;
    const alto = h;
    const pct = progreso;
    const vel = velocidad;
    const estaActivo = activo;
    const nodo = rejilla;

    const consulta = window.matchMedia('(prefers-reduced-motion: reduce)');
    const crear = (): CuadrosTetris =>
      pct !== undefined ? generarCuadrosTetrisProgreso(ancho, alto, pct) : generarCuadrosTetris(ancho, alto);

    let cuadros = crear();
    let indice = 0;
    let ultimo = performance.now();
    let acumulado = 0;

    const pintar = (pos: number) => {
      const tablero = cuadros[pos];
      if (!tablero) return;
      const puntos = nodo.children;
      for (let i = 0; i < puntos.length; i++) {
        const valor = tablero[i] ?? 0;
        (puntos[i] as HTMLElement).style.backgroundColor = valor ? `var(--tetris-celda-${valor})` : '';
      }
    };

    if (consulta.matches || !estaActivo || cuadros.length <= 1) {
      pintar(cuadros.length > 1 ? Math.floor(cuadros.length * 0.55) : 0);
      return;
    }

    pintar(0);
    const controlador = lienzoVisible(
      nodo,
      ahora => {
        if (consulta.matches || !estaActivo) return false;
        acumulado += ahora - ultimo;
        ultimo = ahora;
        if (acumulado > vel * 4) acumulado = vel;
        while (acumulado >= vel) {
          acumulado -= vel;
          indice++;
          if (indice >= cuadros.length) {
            if (pct === undefined) cuadros = crear();
            indice = 0;
          }
        }
        pintar(indice);
        return true;
      },
      true,
    );

    const alCambiar = () => {
      if (consulta.matches) pintar(Math.floor(cuadros.length * 0.55));
      else { ultimo = performance.now(); controlador.pedir(); }
    };
    consulta.addEventListener('change', alCambiar);
    return () => {
      consulta.removeEventListener('change', alCambiar);
      controlador.destruir();
    };
  });
</script>

<div
  bind:this={rejilla}
  class="tetris-cargador"
  role="status"
  aria-label={etiqueta}
  aria-busy={activo}
  style:--tetris-celda="{tamanoCelda}px"
  style:--tetris-espacio="{espacio}px"
  style:grid-template-columns="repeat({w}, var(--tetris-celda))"
>
  {#each Array.from({ length: w * h }) as _, i (i)}
    <div class="celda"></div>
  {/each}
</div>

<style>
  .tetris-cargador {
    display: grid;
    width: fit-content;
    gap: var(--tetris-espacio);
    flex: none;
    /* 7 tonos bien diferenciados dentro de la paleta de Quimera (Opción 2). */
    --tetris-celda-1: #992f3d;
    --tetris-celda-2: #a8b64f;
    --tetris-celda-3: #d65a6a;
    --tetris-celda-4: #d4e07c;
    --tetris-celda-5: #e5e1e6;
    --tetris-celda-6: #4f6391;
    --tetris-celda-7: #8f9fc9;
    --tetris-celda-8: #ffffff;
    --tetris-celda-9: color-mix(in srgb, var(--txt) 32%, transparent);
  }
  .celda {
    height: var(--tetris-celda);
    border-radius: calc(var(--tetris-celda) / 3);
    background: color-mix(in srgb, var(--txt) 10%, transparent);
  }
</style>
