import { afterAll, beforeEach, describe, expect, test } from 'bun:test';
import { CLAVE_FOTO, transicionesAvisos, type AvisoSistema } from './avisosSistema';
import { fijarAvisosActivos, procesarAvisos, reiniciarAvisos } from './vigilanteAvisos';
import type { ObjetivoPersistente, TareaObjetivo } from './objetivos';

const fase = (extra: Partial<TareaObjetivo> = {}) => ({ id: 'identificador-privado', estado: 'en_curso', intentos: 1, mision: 'm1', depende_de: [], revision_manual: false, motivo: 'dato privado', ...extra }) as TareaObjetivo;
const objetivo = (estado: string, tareas: TareaObjetivo[] = [fase()], id = 'secreto') => ({ id, titulo: 'cliente privado', estado, tareas }) as ObjetivoPersistente;
const cuerpos = (antes: ObjetivoPersistente[], despues: ObjetivoPersistente[]) =>
  transicionesAvisos(transicionesAvisos(null, antes).foto, despues).avisos.map((a) => a.cuerpo);

describe('transiciones de avisos', () => {
  test('la primera foto es silenciosa y el cierre del objetivo es un solo aviso genérico', () => {
    const inicial = transicionesAvisos(null, [objetivo('en_curso')]);
    expect(inicial.avisos).toEqual([]);
    const terminado = objetivo('verificado', [fase({ estado: 'verificada' })]);
    const cambio = transicionesAvisos(inicial.foto, [terminado]);
    expect(cambio.avisos.map((a) => a.cuerpo)).toEqual(['Un objetivo terminó verificado.']);
    expect(JSON.stringify(cambio.avisos)).not.toMatch(/secreto|cliente privado|dato privado|identificador-privado/);
    expect(transicionesAvisos(cambio.foto, [terminado]).avisos).toEqual([]);
  });

  test('un segundo fallo de la misma fase vuelve a avisar', () => {
    const fallo = objetivo('pausado', [fase({ estado: 'fallida' })]);
    expect(cuerpos([fallo], [objetivo('pausado', [fase({ estado: 'fallida', mision: 'm2', intentos: 2 })])])).toEqual(['Una fase falló o quedó bloqueada.']);
  });

  test('integrar una fase ya avisada no repite el aviso', () => {
    const pendiente = objetivo('pausado', [fase({ estado: 'verificada', rama_fase: 'castor/fase/x' })]);
    expect(cuerpos([objetivo('en_curso')], [pendiente])).toEqual(['Una fase terminó verificada y espera integración.']);
    expect(cuerpos([pendiente], [objetivo('pausado', [fase({ estado: 'verificada', rama_fase: 'castor/fase/x', integrada_en: 'abc' })])])).toEqual([]);
  });

  test('aprobación de fase y espera del objetivo generan un solo aviso', () => {
    expect(cuerpos([objetivo('en_curso')], [objetivo('esperando_operador', [fase({ estado: 'esperando_aprobacion' })])])).toEqual(['Una fase necesita tu aprobación o atención.']);
  });

  test('la revisión manual no avisa hasta que se cumplen las dependencias', () => {
    const manual = fase({ id: 'b', estado: 'pendiente', intentos: 0, mision: null, revision_manual: true, depende_de: ['a'] });
    const bloqueada = objetivo('pausado', [fase({ id: 'a' }), manual]);
    expect(cuerpos([], [bloqueada])).toEqual([]);
    expect(cuerpos([bloqueada], [objetivo('pausado', [fase({ id: 'a', estado: 'verificada' }), manual])])).toHaveLength(2);
  });

  test('cancelados en silencio y más de tres novedades se agrupan', () => {
    expect(cuerpos([objetivo('en_curso')], [objetivo('cancelado', [fase({ estado: 'fallida' })])])).toEqual([]);
    const ids = ['1', '2', '3', '4'];
    expect(cuerpos(ids.map((i) => objetivo('en_curso', [fase()], i)), ids.map((i) => objetivo('verificado', [fase({ estado: 'verificada' })], i)))).toEqual(['Hay 4 novedades en fases y objetivos.']);
  });
});

describe('persistencia entre recargas', () => {
  const memoria = new Map<string, string>();
  const original = globalThis.localStorage;
  let escrituras = 0;
  globalThis.localStorage = { getItem: (k: string) => memoria.get(k) ?? null, setItem: (k: string, v: string) => { escrituras++; memoria.set(k, v); } } as Storage;
  const enviados: AvisoSistema[] = [];
  const pasar = (o: ObjetivoPersistente) => procesarAvisos([o], async (a) => void enviados.push(...a));
  const hecho = objetivo('verificado', [fase({ estado: 'verificada' })]);
  beforeEach(() => { memoria.clear(); enviados.length = 0; escrituras = 0; reiniciarAvisos(); });
  afterAll(() => { globalThis.localStorage = original; reiniciarAvisos(); });

  test('recargar no duplica y lo ocurrido con la app cerrada avisa una vez', () => {
    pasar(objetivo('en_curso'));
    reiniciarAvisos();
    pasar(hecho);
    reiniciarAvisos();
    pasar(hecho);
    expect(enviados).toHaveLength(1);
  });

  test('un sondeo sin novedades no vuelve a escribir la foto', () => {
    pasar(objetivo('en_curso'));
    expect(escrituras).toBe(1);
    pasar(objetivo('en_curso'));
    reiniciarAvisos();
    pasar(objetivo('en_curso'));
    expect(escrituras).toBe(1);
    pasar(hecho);
    expect(escrituras).toBe(2);
  });

  test('apagados actualiza la foto y una foto corrupta no provoca avalancha', () => {
    pasar(objetivo('en_curso'));
    fijarAvisosActivos(false);
    pasar(hecho);
    fijarAvisosActivos(true);
    pasar(hecho);
    memoria.set(CLAVE_FOTO, '{roto');
    reiniciarAvisos();
    pasar(hecho);
    expect(enviados).toEqual([]);
  });
});
