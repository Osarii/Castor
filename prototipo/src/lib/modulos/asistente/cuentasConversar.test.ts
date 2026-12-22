import { expect, test } from 'bun:test';
import { cuentaParaGuardar, opcionesCuenta, type CuentaClaude } from './cuentasConversar';

const cuenta = (id: string, datos: Partial<CuentaClaude> = {}): CuentaClaude =>
  ({ id, nombre: id, sesion_iniciada: true, predeterminada: id === 'predeterminada', elegida: false, ...datos });

test('ofrece solo cuentas con sesión y marca la que se usa', () => {
  const cuentas = [cuenta('predeterminada'), cuenta('trabajo', { elegida: true, sesion_iniciada: false }), cuenta('otra')];
  expect(opcionesCuenta(cuentas, '')).toEqual([
    { id: 'predeterminada', nombre: 'predeterminada', enUso: false },
    { id: 'otra', nombre: 'otra', enUso: false },
  ]);
  expect(opcionesCuenta(cuentas, 'otra').filter(c => c.enUso).map(c => c.id)).toEqual(['otra']);
});

test('sin elección en Ajustes usa la predeterminada', () => {
  expect(opcionesCuenta([cuenta('predeterminada'), cuenta('otra')], '').find(c => c.enUso)?.id).toBe('predeterminada');
});

test('una cuenta propia eliminada no oculta las demás', () => {
  expect(opcionesCuenta([cuenta('predeterminada')], 'borrada')).toEqual([
    { id: 'predeterminada', nombre: 'predeterminada', enUso: false },
  ]);
});

test('volver a la cuenta de Ajustes borra la elección propia', () => {
  const cuentas = [cuenta('predeterminada'), cuenta('trabajo', { elegida: true })];
  expect(cuentaParaGuardar(cuentas, 'trabajo')).toBe('');
  expect(cuentaParaGuardar(cuentas, 'predeterminada')).toBe('predeterminada');
});
