import { describe, expect, test } from 'bun:test';
import {
  ETIQUETAS_ESTADO_DB,
  etiquetaEmpresario,
  etiquetaEstadoTrabajo,
  etiquetaTomadoPorTi,
  tienePresupuestoReal,
} from './estadosTrabajo';

describe('estadosTrabajo y helpers honestos', () => {
  test('devuelve las etiquetas reales para todos los estados de la base de datos', () => {
    expect(etiquetaEstadoTrabajo('recibido')).toBe('Recibido');
    expect(etiquetaEstadoTrabajo('revision')).toBe('En revisión');
    expect(etiquetaEstadoTrabajo('propuesta')).toBe('Propuesta enviada');
    expect(etiquetaEstadoTrabajo('aceptado')).toBe('Aceptado por el empresario');
    expect(etiquetaEstadoTrabajo('en_marcha')).toBe('En marcha');
    expect(etiquetaEstadoTrabajo('pausado')).toBe('Pausado');
    expect(etiquetaEstadoTrabajo('terminado')).toBe('Terminado');
    expect(Object.keys(ETIQUETAS_ESTADO_DB)).toHaveLength(7);
  });

  test('arma la etiqueta de trabajo tomado sin afirmar ejecución inexistente', () => {
    expect(etiquetaTomadoPorTi('revision')).toBe('Tomado por ti · en revisión');
    expect(etiquetaTomadoPorTi('pausado')).toBe('Tomado por ti · pausado');
  });

  test('formatea el encabezado del empresario con datos reales o fallback honesto', () => {
    expect(etiquetaEmpresario('Ana Pérez', 'Ferretería Norte')).toBe('Ferretería Norte · Ana Pérez');
    expect(etiquetaEmpresario('Ana Pérez', '')).toBe('Ana Pérez');
    expect(etiquetaEmpresario('', 'Ferretería Norte')).toBe('Ferretería Norte');
    expect(etiquetaEmpresario('', '')).toBe('Empresario');
    expect(etiquetaEmpresario(null, undefined)).toBe('Empresario');
  });

  test('oculta el bloque de presupuesto cuando no hay montos reales', () => {
    expect(tienePresupuestoReal({ presupuestoMin: 0, presupuestoMax: 0 })).toBe(false);
    expect(tienePresupuestoReal({})).toBe(false);
    expect(tienePresupuestoReal({ presupuestoMin: 1200, presupuestoMax: 2400 })).toBe(true);
  });
});
