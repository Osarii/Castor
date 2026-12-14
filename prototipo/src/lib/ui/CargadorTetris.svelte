<script lang="ts">
  import { onMount } from 'svelte';
  import { lienzoVisible } from './movimiento/lienzoVisible';
  import { generarCuadrosTetris, type CuadrosTetris } from './movimiento/tetrisModelo';

  interface Props {
    columnas?: number;
    filas?: number;
    tamanoCelda?: number;
    espacio?: number;
    velocidad?: number;
    activo?: boolean;
    etiqueta?: string;
  }

  let {
    columnas = 8,
    filas = 14,
    tamanoCelda = 4,
    espacio = 1.5,
    velocidad = 55,
    activo = true,
    etiqueta = 'Fase en curso',
  }: Props = $props();

  const w = $derived(Math.max(4, Math.round(columnas)));
  const h = $derived(Math.max(6, Math.round(filas)));

  let rejilla: HTMLDivElement | undefined;

  onMount(() => {
    if (!rejilla) return;
    const consulta = window.matchMedia('(prefers-reduced-motion: reduce)');
    let cuadros: CuadrosTetris = generarCuadrosTetris(w, h);
    let indice = 0;
    let ultimo = performance.now();
    let acumulado = 0;

    const pintar = (pos: number) => {
      if (!rejilla) return;
      const tablero = cuadros[pos];
      if (!tablero) return;
      const puntos = rejilla.children;
      for (let i = 0; i < puntos.length; i++) {
        const valor = tablero[i] ?? 0;
        (puntos[i] as HTMLElement).style.backgroundColor = valor ? `var(--tetris-celda-${valor})` : '';
      }
    };

    if (consulta.matches || !activo) {
      pintar(Math.floor(cuadros.length * 0.55));
      return;
    }

    pintar(0);
    const controlador = lienzoVisible(
      rejilla,
      ahora => {
        if (consulta.matches || !activo) return false;
        acumulado += ahora - ultimo;
        ultimo = ahora;
        if (acumulado > velocidad * 4) acumulado = velocidad;
        while (acumulado >= velocidad) {
          acumulado -= velocidad;
          indice++;
          if (indice >= cuadros.length) {
            cuadros = generarCuadrosTetris(w, h);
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
    /* 7 tonos estrictamente derivados de la paleta de Quimera (Opción 2). */
    --tetris-celda-1: #992f3d;
    --tetris-celda-2: #a8b64f;
    --tetris-celda-3: #c44e5e;
    --tetris-celda-4: #c3ce6e;
    --tetris-celda-5: #e5e1e6;
    --tetris-celda-6: #52638a;
    --tetris-celda-7: #7a8bb3;
    --tetris-celda-8: #ffffff;
    --tetris-celda-9: color-mix(in srgb, var(--txt) 32%, transparent);
  }
  .celda {
    height: var(--tetris-celda);
    border-radius: calc(var(--tetris-celda) / 3);
    background: color-mix(in srgb, var(--txt) 10%, transparent);
  }
</style>
