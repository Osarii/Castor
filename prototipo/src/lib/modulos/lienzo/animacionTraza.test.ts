import { expect, test } from 'bun:test';
import { reproducirHitos } from '$lib/ui/trazaTiempo';

test('la reproducción actualiza el avance en los eventos registrados y termina en el último', async () => {
  const mostrados: number[] = [];
  await new Promise<void>(terminar => reproducirHitos([0, 10, 20, 30], 10, hito => mostrados.push(hito), terminar));
  expect(mostrados).toEqual([20, 30]);
});

test('pausar o desmontar la traza cancela la siguiente actualización', async () => {
  const mostrados: number[] = [];
  let terminada = false;
  const cancelar = reproducirHitos([10, 20], 0, hito => mostrados.push(hito), () => terminada = true);
  cancelar?.();
  await Bun.sleep(25);
  expect(mostrados).toEqual([]);
  expect(terminada).toBe(false);
  reproducirHitos([10, 20], 20, hito => mostrados.push(hito), () => terminada = true);
  expect(terminada).toBe(true);
});
