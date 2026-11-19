import { describe, expect, test } from 'bun:test';
import {
  MAX_REPARACIONES,
  siguientePaso,
  type EstadoActual,
  type ResultadoIntento,
} from './reparaciones';

const FALLO: ResultadoIntento = { ok: false, motivo: 'No encontró el archivo de ventas.' };
const OK: ResultadoIntento = { ok: true };

function enMarcha(reparaciones = 0): EstadoActual {
  return { estado: 'en_marcha', reparaciones };
}

describe('siguientePaso · casos felices', () => {
  test('un intento correcto termina el trabajo sin sumar reparaciones', () => {
    expect(siguientePaso(enMarcha(), OK)).toEqual({
      estado: 'terminado',
      reparaciones: 0,
      avisarFde: false,
    });
  });

  test('el primer fallo deja el trabajo reparando con 1 reparación', () => {
    expect(siguientePaso(enMarcha(), FALLO)).toEqual({
      estado: 'reparando',
      reparaciones: 1,
      avisarFde: false,
    });
  });

  test('el segundo fallo deja el trabajo reparando con 2 reparaciones', () => {
    expect(siguientePaso({ estado: 'reparando', reparaciones: 1 }, FALLO)).toEqual({
      estado: 'reparando',
      reparaciones: 2,
      avisarFde: false,
    });
  });
});

describe('siguientePaso · regla de las 3 reparaciones', () => {
  test('tres reparaciones fallidas agotan el límite y el cuarto fallo pausa el trabajo', () => {
    let paso = siguientePaso(enMarcha(), FALLO);
    expect(paso.estado).toBe('reparando');

    paso = siguientePaso(paso, FALLO);
    expect(paso.estado).toBe('reparando');
    expect(paso.reparaciones).toBe(2);

    paso = siguientePaso(paso, FALLO);
    expect(paso).toEqual({ estado: 'reparando', reparaciones: 3, avisarFde: false });

    paso = siguientePaso(paso, FALLO);
    expect(paso).toEqual({ estado: 'pausado', reparaciones: MAX_REPARACIONES, avisarFde: true });
  });

  test('un ok después de 2 fallos termina el trabajo y conserva el conteo', () => {
    const trasDosFallos: EstadoActual = { estado: 'reparando', reparaciones: 2 };
    expect(siguientePaso(trasDosFallos, OK)).toEqual({
      estado: 'terminado',
      reparaciones: 2,
      avisarFde: false,
    });
  });

  test('un trabajo pausado no se puede reparar otra vez', () => {
    const pausado: EstadoActual = { estado: 'pausado', reparaciones: 3 };
    expect(() => siguientePaso(pausado, FALLO)).toThrow('pausado');
  });

  test('un trabajo terminado no admite intentos nuevos', () => {
    const terminado: EstadoActual = { estado: 'terminado', reparaciones: 2 };
    expect(() => siguientePaso(terminado, OK)).toThrow('terminó');
  });

  test('al fallar con las 3 reparaciones ya intentadas se pausa sin cambiar el conteo', () => {
    const inconsistente: EstadoActual = { estado: 'en_marcha', reparaciones: 3 };
    expect(siguientePaso(inconsistente, FALLO)).toEqual({
      estado: 'pausado',
      reparaciones: MAX_REPARACIONES,
      avisarFde: true,
    });
  });
});

describe('siguientePaso · entradas inválidas', () => {
  test('rechaza un estado desconocido', () => {
    expect(() =>
      siguientePaso({ estado: 'vuelando' as never, reparaciones: 0 }, OK),
    ).toThrow(TypeError);
  });

  test('rechaza reparaciones negativas o no enteras', () => {
    expect(() => siguientePaso({ estado: 'en_marcha', reparaciones: -1 }, OK)).toThrow(RangeError);
    expect(() => siguientePaso({ estado: 'en_marcha', reparaciones: 1.5 }, OK)).toThrow(RangeError);
  });

  test('rechaza más de 3 reparaciones en la entrada', () => {
    expect(() => siguientePaso({ estado: 'en_marcha', reparaciones: 4 }, OK)).toThrow(RangeError);
  });

  test('rechaza un resultado nulo o sin la marca ok', () => {
    expect(() => siguientePaso(enMarcha(), null as never)).toThrow(TypeError);
    expect(() => siguientePaso(enMarcha(), {} as never)).toThrow(TypeError);
  });

  test('rechaza un fallo sin motivo', () => {
    expect(() => siguientePaso(enMarcha(), { ok: false, motivo: '  ' })).toThrow(TypeError);
  });
});
