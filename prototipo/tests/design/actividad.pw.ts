import { test, expect } from '@playwright/test';
import { readFileSync } from 'node:fs';
import { RegistroActividad } from '../../src/lib/modulos/persistente/actividadVisibleModelo';

test('reproduce 1 000 eventos sin agentes y mide actualizaciones y DOM', async ({ page }) => {
  const ruta = process.env.ACTIVIDAD_JSONL;
  test.skip(!ruta, 'Indique ACTIVIDAD_JSONL con la traza real de solo lectura.');
  const pasos = readFileSync(ruta!, 'utf8').trim().split('\n').slice(0, 1000).map(linea => JSON.parse(linea));
  expect(pasos).toHaveLength(1000);
  const errores: string[] = [];
  page.on('pageerror', error => errores.push(error.message));
  await page.goto('/tests/design/actividad.html');
  await page.waitForFunction(() => 'agregarActividad' in window);
  const medidas = await page.evaluate(async pasos => {
    const tiempos: number[] = [];
    for (const paso of pasos) {
      tiempos.push(await (window as any).agregarActividad([paso]));
    }
    const ordenados = tiempos.slice(800).sort((a, b) => a - b);
    return { eventos: pasos.length, elementos: document.querySelector('.traza')!.querySelectorAll('*').length,
      nodos: (() => { const w = document.createTreeWalker(document.querySelector('.traza')!, NodeFilter.SHOW_ALL);
        let n = 0; while (w.nextNode()) n++; return n; })(),
      mediaMs: tiempos.slice(800).reduce((a, b) => a + b, 0) / 200,
      p95Ms: ordenados[Math.floor(ordenados.length * .95)] };
  }, pasos);
  console.log(JSON.stringify(medidas));
  await expect(page.getByRole('tree')).toBeVisible();
  expect(medidas.elementos).toBeLessThan(600);
  await page.screenshot({ path: 'node_modules/.cache/actividad-1000.png', fullPage: true });
  expect(errores).toEqual([]);
});

test('Fases conserva 1 000 eventos en vivo y permite recorrer el registro completo', async ({ page }) => {
  const ruta = process.env.ACTIVIDAD_JSONL;
  test.skip(!ruta, 'Indique ACTIVIDAD_JSONL con la traza real de solo lectura.');
  const pasos = readFileSync(ruta!, 'utf8').trim().split('\n').slice(0, 1000).map(linea => JSON.parse(linea));
  await page.clock.install();
  await page.goto('/tests/design/actividad.html?fases');
  await page.waitForFunction(() => 'agregarActividad' in window);
  for (let i = 0; i < pasos.length; i += 20) {
    await page.evaluate(pasos => (window as any).agregarActividad(pasos), pasos.slice(i, i + 20));
    await page.clock.runFor(1100);
  }
  await expect(page.getByRole('button', { name: 'Ver todo · 1000 eventos' })).toBeVisible();
  await expect(page.getByRole('tree')).toBeVisible();
  expect(await page.locator('.traza *').count()).toBeLessThan(600);
  expect(await page.locator('canvas').count()).toBe(0);
  await page.getByRole('button', { name: 'Ver todo · 1000 eventos' }).click();
  const registro = page.getByRole('region', { name: 'Registro completo de actividad' });
  const esperado = new RegistroActividad();
  esperado.agregar(pasos);
  let grupos = 0;
  do {
    grupos += await registro.locator('li').count();
    expect(await registro.locator('li').count()).toBeLessThanOrEqual(60);
    if (await registro.getByRole('button', { name: 'Ver anteriores' }).isDisabled()) break;
    await registro.getByRole('button', { name: 'Ver anteriores' }).click();
  } while (true);
  expect(grupos).toBe(esperado.pagina().total);
  await registro.getByRole('button', { name: /Ver registro/ }).first().click();
  await expect(registro.locator('pre').first()).toContainText(pasos[0].id);
  await page.screenshot({ path: 'node_modules/.cache/fases-1000.png', fullPage: true });
});
