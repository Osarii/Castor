import { expect, test } from 'bun:test';
import type { Proyecto } from '$lib/tipos';
import type { FilaConsumo } from '$lib/servicios/consumo';
import type { Automatizacion } from '$lib/modulos/automatizaciones/modelo';
import type { CuotaCuenta } from '$lib/shell/cuotaEstadoModelo';
import type { TareaProyecto } from './hoyModelo';
import { consumoHoy, cuotasHoy, graficaConsumoHoy, proximoHoy } from './recursosHoyModelo';

const hoy = new Date(2026, 11, 9, 8);

test('consumo agrupa recibos en horas locales y conserva tarifas y datos parciales', () => {
  expect(consumoHoy([], {}, hoy)).toMatchObject({ llamadas: 0, fechas: [], costo: { disponible: false } });
  const recibo = { agent: 'claude', role: 'auditor', fecha_ms: +hoy, uso: { entrada: 12, salida: 8, cache_lectura: 9 } };
  const fila = { recibos: [recibo, { ...recibo, fecha_ms: +hoy + 3600000, uso: null },
    { ...recibo, fecha_ms: +hoy, costo_api: { usd: 0.5, fecha_tarifa: '2026-12-01' } },
    { ...recibo, fecha_ms: +hoy, modelo: 'gpt-5.5' },
    { ...recibo, fecha_ms: +hoy, modelo: 'personalizado' },
    { ...recibo, fecha_ms: +new Date(2026, 11, 8, 23) }, { ...recibo, fecha_ms: null }] } as FilaConsumo;
  const uso = consumoHoy([fila], { personalizado: { entrada: 1 } }, hoy);
  expect(uso.llamadas).toBe(5);
  expect(uso.horas[8]).toEqual({ hora: 8, llamadas: 4, tokens: 80 });
  expect(uso.horas[9]).toEqual({ hora: 9, llamadas: 1, tokens: undefined });
  expect(uso.costosPorHora[8]).toMatchObject({ disponible: true, parcial: true });
  expect(uso.costosPorHora[9].disponible).toBe(false);
  expect(uso.costo).toMatchObject({ parcial: true, disponible: true });
  expect(uso.costo.valor).toBeGreaterThan(0.5);
  expect(uso.fechas).toEqual(['2026-11-27', '2026-12-01']);
  expect(uso.personalizada).toBe(true);
  expect(uso.total.cache_lectura).toBe(36);
});

test('la gráfica escala los datos, abrevia marcas y presenta cada métrica y el costo de su hora', () => {
  const recibo = { agent: 'claude', role: 'auditor', fecha_ms: +hoy, uso: { entrada: 182_000 }, costo_api: { usd: .15, fecha_tarifa: null } };
  const mayor = { ...recibo, fecha_ms: +hoy - 2 * 3_600_000, uso: { entrada: 1_100_000 }, costo_api: undefined };
  const uso = consumoHoy([{ recibos: [recibo, mayor] } as FilaConsumo], {}, hoy);
  const tokens = graficaConsumoHoy(uso, 'tokens', +hoy);
  expect(tokens).toMatchObject({ actual: 8, maximo: 1_200_000, total: 1_282_000, marcas: [{ texto: '1,2 M' }, { texto: '600 mil' }] });
  expect(tokens.barras).toHaveLength(24);
  expect(tokens.barras[8]).toMatchObject({ hora: '08:00', etiqueta: '182 mil tokens', actual: true, costo: expect.stringContaining('0,15') });
  expect(tokens.barras[6]).toMatchObject({ hora: '06:00', actual: false, costo: undefined });
  expect(tokens.barras[0].etiqueta).toBe('Tokens sin datos');
  const llamadas = graficaConsumoHoy(uso, 'llamadas', +hoy);
  expect(llamadas).toMatchObject({ maximo: 2, total: 2 });
  expect(llamadas.barras[8]).toMatchObject({ etiqueta: '1 llamada', valor: 1, costo: tokens.barras[8].costo });
  expect(llamadas.barras[0].etiqueta).toBe('0 llamadas');
});

test('la gráfica señala el estado vacío cuando faltan recibos o datos de la métrica', () => {
  for (const uso of [undefined, consumoHoy([], {}, hoy)]) {
    expect(graficaConsumoHoy(uso, 'llamadas', +hoy)).toMatchObject({ maximo: 0, marcas: [], total: 0 });
  }
  const fila = { recibos: [{ agent: 'claude', role: 'auditor', fecha_ms: +hoy, uso: null }] } as FilaConsumo;
  const uso = consumoHoy([fila], {}, hoy);
  expect(graficaConsumoHoy(uso, 'tokens', +hoy).maximo).toBe(0);
  expect(graficaConsumoHoy(uso, 'llamadas', +hoy).maximo).toBe(2);
});

test('el CSS de las tarjetas de Hoy usa el motor y contempla movimiento reducido', async () => {
  for (const archivo of ['AvanceHoy.svelte', 'RecursosHoy.svelte']) {
    const fuente = await Bun.file(new URL(archivo, import.meta.url)).text();
    const css = fuente.split('<style>')[1];
    expect(css).toContain('prefers-reduced-motion: reduce');
    expect(css).not.toMatch(/@keyframes|\btransition(?:-[\w-]+)?\s*:/);
    expect(css).not.toMatch(/\b(?:will-change|filter|backdrop-filter|box-shadow)\s*:|translateZ\(/);
    if (archivo === 'AvanceHoy.svelte') {
      expect(fuente).toContain('style:background={colorEstado(estado)}');
      expect(fuente).toContain('bucleLineal');
      expect(fuente).toContain('movimientoReducido()');
      expect(fuente).toContain("animacion !== 'ninguna'");
      expect(fuente).not.toContain('.animate(');
    }
    else expect(fuente).toContain('Sin consumo registrado hoy');
  }
});

test('Próximo ordena reinicios, reintentos y avisos y excluye lecturas vencidas y planes pausados', () => {
  const ahora = +hoy;
  const a = ahora + 1000, b = ahora + 2000, c = ahora + 3000;
  const cuentas = new Map<string, CuotaCuenta>([
    ['codex:a', { proveedor: 'codex', nombre: 'Personal', lectura: { proveedor: 'codex', cuenta: 'a', recibidoEn: ahora,
      motivo: null, datos: { primary: { windowDurationMins: 300, usedPercent: 100, resetsAt: b / 1000 },
        secondary: { windowDurationMins: 10080, usedPercent: 30, resetsAt: ahora / 1000 } } } }],
    ['claude:b', { proveedor: 'claude', nombre: 'Trabajo' }],
  ]);
  const cuotas = cuotasHoy(cuentas, ahora);
  expect(cuotas[0].ventanas).toHaveLength(1);
  expect(cuotas[0].ventanas[0].restante).toBe(0);
  expect(cuotas[1].ventanas).toEqual([]);
  const tarea = { id: 't', proyecto: { nombre: 'Generador' } as Proyecto, objetivo: { tareas: [
    { id: 'f', estado: 'pendiente', espera_cuota: { agente: 'codex', hasta_unix: a / 1000, hora_conocida: false } },
  ] } } as TareaProyecto;
  const auto = { id: 'a', titulo: 'Verificar', objetivo: 't', proxima: c, pausada: false } as Automatizacion;
  const filas = proximoHoy([tarea, { ...tarea, objetivo: { ...tarea.objetivo, pausado: true } }], cuotas,
    [auto, { ...auto, id: 'inactiva', pausada: true }, { ...auto, id: 'vencida', proxima: ahora }], ahora);
  expect(filas.map(f => f.fecha)).toEqual([a, b, c]);
  expect(filas.map(f => f.detalle)).toEqual(['Espera cuota de Codex · Reintento previsto', 'Reinicio de cuota · Sesión', 'Solicitud de aprobación']);
  expect(proximoHoy([], [], [], ahora)).toEqual([]);
});
