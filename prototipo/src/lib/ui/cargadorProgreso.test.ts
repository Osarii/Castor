import { expect, test } from 'bun:test';
import { idsCargador, porcentajeCargador } from './cargadorProgresoModelo';

const componente = await Bun.file(new URL('./CargadorProgreso.svelte', import.meta.url)).text();
const accion = await Bun.file(new URL('./movimiento/girarIndicador.svelte.ts', import.meta.url)).text();

test('el porcentaje limita, redondea y trata datos no válidos', () => {
  for (const [entrada, salida] of [[-10, 0], [0, 0], [45.4, 45], [45.5, 46], [99.8, 100], [150, 100], [NaN, 0], [Infinity, 100], [-Infinity, 0]]) {
    expect(porcentajeCargador(entrada)).toBe(salida);
  }
});

test('los recursos SVG no colisionan entre instancias ni entre filtro y degradado', () => {
  const recursos = Array.from({ length: 100 }, (_, i) => idsCargador(`svelte-${i}`));
  expect(new Set(recursos.flatMap(ids => Object.values(ids))).size).toBe(200);
  expect(idsCargador('svelte-1')).toEqual(idsCargador('svelte-1'));
  expect(componente).toContain('const instancia = $props.id();');
  expect(componente).toContain('idsCargador(instancia)');
  for (const recurso of ['filtro', 'degradado']) expect(componente).toContain('url(#${ids.' + recurso + '})');
});

test('el port conserva geometría, filtro escalable y colores tokenizados', async () => {
  expect(componente.match(/<svg\b/g)).toHaveLength(1);
  for (const fragmento of ['viewBox="0 0 200 200"', 'stroke-dasharray="180 800"', 'stroke-dasharray="26 54"', 'r="64"', 'stroke-width="23"', 'stroke-linecap="round"', 'stdDeviation="7"', 'operator="atop"', '0 0 0 20 -10', 'gradientUnits="userSpaceOnUse"', 'x1="40" y1="40" x2="160" y2="160"', '<g filter=']) expect(componente).toContain(fragmento);
  expect(componente).not.toMatch(/@keyframes|\banimation\s*:|\btransition\s*:|\.animate\s*\(|requestAnimationFrame|<animate|React|styled-components|#[\da-f]{3,8}\b|rgba?\s*\(|var\(--ok\)|<Orbe|class="skugga"/i);
  const tokens = await Bun.file(new URL('../../app.css', import.meta.url)).text();
  expect(tokens).toContain('--cargador-rosa:#f700a8');
  expect(tokens).toContain('--cargador-naranja:#ff8000');
});

test('el porcentaje accesible conserva espacio a 84 px incluso con tres cifras', () => {
  expect(componente).toContain('role="img"');
  expect(componente).toContain('aria-label={etiqueta');
  expect(componente).toContain('<span aria-hidden="true">{valor}%</span>');
  expect(componente).toContain('font-variant-numeric:tabular-nums');
  // Mono: cuatro glifos de ~0.6 em al 14% del tamaño, dentro del diámetro interior.
  expect(4 * .6 * .14 * 84).toBeLessThan(2 * (64 - 23 / 2) / 200 * 84);
});

test('el motor gira según cada trazo y detiene el indicador oculto o reducido', () => {
  expect(componente).toContain('segundos: 10, inverso: true, visible');
  expect(componente).toContain('segundos: 3, visible');
  expect(componente).toContain('transform-box:view-box; transform-origin:100px 100px');
  for (const fragmento of ['giroContinuo(', 'reducido.current || movimientoReducido()', 'IntersectionObserver', 'visibilitychange', 'enPantalla && ventanaVisible', 'opciones.visible?.()', 'giro?.pause()', 'giro?.cancel()', 'observador.disconnect()', "removeEventListener('visibilitychange'"]) expect(accion).toContain(fragmento);
});

test('Hoy usa el nuevo indicador y conserva el orbe de cabecera', async () => {
  const hoy = await Bun.file(new URL('../modulos/hoy/Hoy.svelte', import.meta.url)).text();
  expect(hoy).toContain('<CargadorProgreso porcentaje={pctFase} tamano={84}');
  expect(hoy).toContain('Fase ${indice + 1} en curso (${pctFase} %)');
  expect(hoy.match(/<Orbe\b/g)).toHaveLength(1);
  expect(hoy).not.toMatch(/anilloProgreso|RADIO_PROGRESO|CIRCUNFERENCIA_PROGRESO|progreso-pct|progreso-punto|progreso-anillo/);
});
