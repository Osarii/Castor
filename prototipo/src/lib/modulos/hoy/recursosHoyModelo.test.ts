import { expect, test } from 'bun:test';
import type { Proyecto } from '$lib/tipos';
import type { FilaConsumo } from '$lib/servicios/consumo';
import type { Automatizacion } from '$lib/modulos/automatizaciones/modelo';
import type { CuotaCuenta } from '$lib/shell/cuotaEstadoModelo';
import type { TareaProyecto } from './hoyModelo';
import { consumoHoy, cuotasHoy, proximoHoy } from './recursosHoyModelo';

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
  expect(uso.costo).toMatchObject({ parcial: true, disponible: true });
  expect(uso.costo.valor).toBeGreaterThan(0.5);
  expect(uso.fechas).toEqual(['2026-11-27', '2026-12-01']);
  expect(uso.personalizada).toBe(true);
  expect(uso.total.cache_lectura).toBe(36);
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
