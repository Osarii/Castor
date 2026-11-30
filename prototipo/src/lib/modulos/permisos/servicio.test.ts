import { expect, test } from 'bun:test';
import { guardarModoPredeterminado, leerModoPredeterminado, prepararPermisos } from './servicio';
import type { NuevoObjetivoInput } from '$lib/servicios/objetivos';

test('preferencia local, valores corruptos y snapshot de una tarea nueva', () => {
  const anterior = Object.getOwnPropertyDescriptor(globalThis, 'localStorage');
  let guardado: string | null = null;
  Object.defineProperty(globalThis, 'localStorage', { configurable: true, value: {
    getItem: () => guardado,
    setItem: (_: string, valor: string) => { guardado = valor; },
  } });
  try {
    expect(leerModoPredeterminado()).toBe('completo');
    guardado = 'full';
    expect(leerModoPredeterminado()).toBe('medio');
    const datos: NuevoObjetivoInput = { solicitud_id: 'id', titulo: 'Web', tareas: [],
      politica: { modo: 'supervisado', intentos_por_agente: 1, intentos_totales: 1, sustituciones: 0, estancamiento: 1 } };
    const nuevo = prepararPermisos(datos);
    expect(nuevo.politica.permisos).toBe('medio');
    guardarModoPredeterminado('estricto');
    expect(leerModoPredeterminado()).toBe('estricto');
    expect(prepararPermisos(datos).politica.permisos).toBe('estricto');
    expect(nuevo.politica.permisos).toBe('medio');
    expect(datos.politica.permisos).toBeUndefined();
    guardado = null;
    expect(prepararPermisos(datos).politica.permisos).toBe('completo');
    // Completo ya confirmado en Ajustes se adjunta explícitamente a cada nueva solicitud.
    guardarModoPredeterminado('completo');
    expect(prepararPermisos(datos).permisos_confirmados).toBe(true);
    Object.defineProperty(globalThis, 'localStorage', { configurable: true, get: () => { throw new Error('Sin almacenamiento'); } });
    expect(leerModoPredeterminado()).toBe('completo');
    expect(() => guardarModoPredeterminado('completo')).toThrow('Sin almacenamiento');
  } finally {
    if (anterior) Object.defineProperty(globalThis, 'localStorage', anterior);
    else Reflect.deleteProperty(globalThis, 'localStorage');
  }
});
