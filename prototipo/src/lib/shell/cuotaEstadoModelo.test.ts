import { expect, test } from 'bun:test';
import { cuotasBarra, resumirCuotas, type CuotaCuenta } from './cuotaEstadoModelo';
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

test('la barra muestra cada cuenta y el número de la que más tiene', () => {
  const [codex, claude, gravity] = cuotasBarra([
    cuenta('codex', 'Principal', ventana(100), ventana(20, 10080)),
    cuenta('codex', 'Trabajo', ventana(30), ventana(45, 10080)),
    cuenta('claude', 'Personal', ventana(100)),
    cuenta('agy', 'Sin sesión'),
  ], ahora);
  expect(codex).toMatchObject({ proveedor: 'Codex', cuentas: [0, 55], texto: '55 %', agotada: false });
  expect(codex.detalle).toContain('Codex · Principal · sesión 0 %');
  expect(claude).toMatchObject({ cuentas: [0], agotada: true });
  expect(claude.texto).toStartWith('vuelve a las');
  expect(gravity).toMatchObject({ cuentas: [null], texto: 'sin dato', agotada: false });
});

test('una cuenta sin leer no se cuenta como agotada', () => {
  expect(cuotasBarra([cuenta('codex', 'Principal', ventana(100)), cuenta('codex', 'Otra')], ahora)[0]).toMatchObject({ agotada: false, texto: '0 %' });
  expect(cuotasBarra([cuenta('claude', 'Personal', { ...ventana(100), resetsAt: null })], ahora)[0]).toMatchObject({ agotada: true, texto: 'sin cuota' });
  expect(cuotasBarra([], ahora)).toEqual([]);
});
