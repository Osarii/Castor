import { expect, test } from 'bun:test';
import { resumirCuotas, type CuotaCuenta } from './cuotaEstadoModelo';
import type { Ventana } from '$lib/modulos/cuotas/modelo';

const ahora = new Date(2026, 11, 7, 12).getTime();
const ventana = (usado: number, minutos = 300, reinicio = ahora + 60_000): Ventana =>
  ({ usedPercent: usado, windowDurationMins: minutos, resetsAt: reinicio / 1000 });

function cuenta(proveedor: CuotaCuenta['proveedor'], nombre: string, primary?: Ventana, secondary?: Ventana): CuotaCuenta {
  return { proveedor, nombre, lectura: { proveedor, cuenta: nombre, recibidoEn: ahora, motivo: null, datos: { primary, secondary } } };
}

test('resume la menor cuota vigente entre cuentas y ventanas', () => {
  const { cuota, detalles, menor } = resumirCuotas([
    cuenta('codex', 'Predeterminada', ventana(100, 300, ahora)),
    cuenta('codex', 'Trabajo', ventana(70), ventana(81, 10080)),
    cuenta('claude', 'Personal', ventana(75)),
    cuenta('agy', 'Sin sesión'),
  ], ahora);
  expect(cuota.texto).toStartWith('Cuota más baja: Codex 19 %');
  expect(cuota.detalle).toContain('Trabajo · semana 19 %');
  expect(cuota.agotada).toBeFalse();
  expect(menor).toMatchObject({ restante: 19, proveedor: 'Codex', ventana: 'semana' });
  expect(detalles).toContain('Codex · Predeterminada · cuota sin dato');
  expect(detalles).toContain('Gravity · Sin sesión · cuota sin dato');
  expect(detalles).toHaveLength(5);
});

test('distingue agotamiento, reinicio desconocido y ausencia de dato', () => {
  expect(resumirCuotas([cuenta('codex', 'Trabajo', ventana(101))], ahora).cuota.texto).toBe('Cuota sin dato');
  expect(resumirCuotas([], ahora).cuota.texto).toBe('Cuota sin dato');
  const { cuota } = resumirCuotas([cuenta('claude', 'Personal', { ...ventana(100), resetsAt: null })], ahora);
  expect(cuota).toMatchObject({ agotada: true });
  expect(cuota.texto).toContain('0 % · sin hora de reinicio');
});
