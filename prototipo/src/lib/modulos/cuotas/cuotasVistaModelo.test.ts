import { expect, test } from 'bun:test';
import { filasCuota, focoCuotas, resumirCuotas } from './cuotasVistaModelo';
import type { CuentaCuota, Lectura } from './modelo';

test('cuenta coberturas por ventana sin mezclar perfiles o porcentajes', () => {
  const cuentas: CuentaCuota[] = [
    { proveedor: 'codex', id: 'a', nombre: 'A' },
    { proveedor: 'codex', id: 'b', nombre: 'B' },
    { proveedor: 'claude', id: 'a', nombre: 'C' },
  ];
  const lecturas: Record<string, Lectura> = {
    'codex:a': { proveedor: 'codex', cuenta: 'a', recibidoEn: 10, motivo: null, datos: { primary: { usedPercent: 0, windowDurationMins: 300 } } },
  };
  const sesion = resumirCuotas(cuentas, lecturas, 'Sesión', 10);
  expect(sesion.proveedores).toBe(2);
  expect(sesion.conDatos).toBe(1);
  expect(sesion.filas.map(f => f.ventana.usado)).toEqual([0, null, null]);
  expect(resumirCuotas(cuentas, lecturas, 'Semana', 10).conDatos).toBe(0);
});

const codex = (cuenta: string, sesion: number, semana: number, vuelve = 2_000): Lectura => ({ proveedor: 'codex', cuenta, recibidoEn: 1, motivo: null,
  datos: { primary: { usedPercent: sesion, windowDurationMins: 300, resetsAt: vuelve }, secondary: { usedPercent: semana, windowDurationMins: 10080, resetsAt: vuelve + 1_000 } } });
const dos: CuentaCuota[] = [{ proveedor: 'codex', id: 'a', nombre: 'Principal' }, { proveedor: 'codex', id: 'b', nombre: 'Trabajo' }];

test('el foco de cuotas cuenta primero la que se quedó sin cuota', () => {
  const filas = filasCuota(dos, { 'codex:a': codex('a', 100, 100), 'codex:b': codex('b', 10, 30) }, 1_000);
  expect(filas.map(f => [f.agotada, f.restante, f.vuelve])).toEqual([[true, 0, 3_000_000], [false, 70, null]]);
  const foco = focoCuotas(filas);
  expect(foco.titulo).toBe('Codex se quedó sin cuota');
  expect(foco.detalle).toContain('Las otras pueden seguir.');
});

test('una ventana que ya se reinició no se cuenta como agotada y sin lecturas no se inventa nada', () => {
  const [vieja] = filasCuota(dos, { 'codex:a': codex('a', 100, 20) }, 2_500_000);
  expect([vieja.agotada, vieja.restante]).toEqual([false, 80]);
  expect(focoCuotas(filasCuota(dos, {}, 1)).titulo).toBe('Todavía no hay lecturas');
  expect(focoCuotas(filasCuota(dos, { 'codex:b': codex('b', 10, 30) }, 1_000)).detalle).toContain('Codex, Trabajo: le queda 70 %');
});
