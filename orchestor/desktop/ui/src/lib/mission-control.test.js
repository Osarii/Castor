import { describe, expect, test } from 'bun:test';
import {
  calcularPresupuestoInvocaciones,
  esRutaAlcanceValida,
  filtrarMisiones,
  formatearDuracion,
  formatearEstadoPc,
  formatearEstadoServicio,
  formatearMotivoVeredicto,
  formatearVeredicto,
  MANIFIESTOS_EJEMPLO,
  validarManifiestoCliente,
} from './mission-control.js';

describe('Formato de veredictos y estados de Mission Control', () => {
  test('formatea veredictos del motor (VERIFIED, FAILED, BLOCKED, RUNNING, CANCELLED)', () => {
    expect(formatearVeredicto('VERIFIED')).toMatchObject({
      codigo: 'VERIFIED',
      insignia: 'VERIFIED',
      tono: 'exito',
    });
    expect(formatearVeredicto('FAILED')).toMatchObject({
      codigo: 'FAILED',
      insignia: 'FAILED',
      tono: 'error',
    });
    expect(formatearVeredicto('BLOCKED')).toMatchObject({
      codigo: 'BLOCKED',
      insignia: 'BLOCKED',
      tono: 'bloqueo',
    });
    expect(formatearVeredicto('RUNNING')).toMatchObject({
      insignia: 'EN CURSO',
      tono: 'curso',
    });
    expect(formatearVeredicto('CANCELLED')).toMatchObject({
      codigo: 'CANCELLED',
      tono: 'neutro',
    });
  });

  test('formatea veredictos del Auditor independiente (PASS, REPAIR, BLOCK)', () => {
    expect(formatearVeredicto('PASS').tono).toBe('exito');
    expect(formatearVeredicto('REPAIR').tono).toBe('alerta');
    expect(formatearVeredicto('BLOCK').tono).toBe('bloqueo');
  });

  test('formatea estados de servicios (ok, degradado, caido) y de la PC', () => {
    expect(formatearEstadoServicio('ok')).toEqual({
      codigo: 'ok',
      etiqueta: 'Operativo',
      tono: 'exito',
    });
    expect(formatearEstadoServicio('degradado')).toEqual({
      codigo: 'degradado',
      etiqueta: 'Degradado',
      tono: 'alerta',
    });
    expect(formatearEstadoServicio('caido')).toEqual({
      codigo: 'caido',
      etiqueta: 'Caído',
      tono: 'error',
    });

    expect(
      formatearEstadoPc({
        ollama: { disponible: true },
        reranker: { disponible: true },
      }).tono
    ).toBe('exito');

    expect(
      formatearEstadoPc({
        ollama: { disponible: true },
        reranker: { disponible: false },
      }).tono
    ).toBe('alerta');

    expect(
      formatearEstadoPc({
        ollama: { disponible: false },
        reranker: { disponible: false },
      }).tono
    ).toBe('error');
  });

  test('formatea motivos de veredicto y duraciones', () => {
    expect(formatearMotivoVeredicto('TESTS_SCOPE_AND_INDEPENDENT_AUDIT_PASSED')).toContain(
      'Auditor independiente'
    );
    expect(formatearMotivoVeredicto('SCOPE_VIOLATION')).toContain('write_scope');
    expect(formatearDuracion(450)).toBe('450 ms');
    expect(formatearDuracion(45_423)).toBe('45.4 s');
    expect(formatearDuracion(330_901)).toBe('5 min 31 s');
    expect(formatearDuracion(null)).toBe('En curso');
  });
});

describe('Validación del manifiesto S0 del lado de la interfaz', () => {
  test('acepta los manifiestos S0 de ejemplo (E2E_MANIFEST_006 y plantilla)', () => {
    for (const ejemplo of MANIFIESTOS_EJEMPLO) {
      const resultado = validarManifiestoCliente(ejemplo.json);
      expect(resultado.valido).toBe(true);
      expect(resultado.errores).toEqual([]);
      expect(resultado.resumen).not.toBeNull();
    }
  });

  test('calcula el presupuesto de invocaciones según la fórmula S0', () => {
    // 1 + impl + 1 + max_repairs * (impl + 1)
    expect(calcularPresupuestoInvocaciones(2, 2)).toBe(10);
    expect(calcularPresupuestoInvocaciones(1, 1)).toBe(5);
    expect(calcularPresupuestoInvocaciones(2, 0)).toBe(4);
    expect(calcularPresupuestoInvocaciones(0, 2)).toBeNull();
  });

  test('valida rutas exactas de alcance y rechaza comodines o rutas fuera de raíces permitidas', () => {
    expect(esRutaAlcanceValida('src/mission-control-events.js')).toBe(true);
    expect(esRutaAlcanceValida('tests/run-insights.test.js')).toBe(true);
    expect(esRutaAlcanceValida('docs/guia.md')).toBe(true);
    expect(esRutaAlcanceValida('workflows/ci.yml')).toBe(true);

    expect(esRutaAlcanceValida('src/**')).toBe(false);
    expect(esRutaAlcanceValida('src/*.js')).toBe(false);
    expect(esRutaAlcanceValida('package.json')).toBe(false);
    expect(esRutaAlcanceValida('src/../secret.txt')).toBe(false);
    expect(esRutaAlcanceValida('src/.env')).toBe(false);
  });

  test('rechaza JSON malformado, claves faltantes, solapamientos y presupuestos fuera de rango', () => {
    expect(validarManifiestoCliente('').valido).toBe(false);
    expect(validarManifiestoCliente('{invalido').valido).toBe(false);

    const base = JSON.parse(MANIFIESTOS_EJEMPLO[0].json);

    const sinProyecto = { ...base, project: undefined };
    const resSinProyecto = validarManifiestoCliente(JSON.stringify(sinProyecto));
    expect(resSinProyecto.valido).toBe(false);
    expect(resSinProyecto.errores.some((e) => e.includes('project'))).toBe(true);

    const conSolapamiento = structuredClone(base);
    conSolapamiento.assignments[1].write_scope = ['src/mission-control-events.js'];
    const resSolapado = validarManifiestoCliente(JSON.stringify(conSolapamiento));
    expect(resSolapado.valido).toBe(false);
    expect(resSolapado.errores.some((e) => e.includes('solapado'))).toBe(true);

    const conPresupuestoExcesivo = structuredClone(base);
    conPresupuestoExcesivo.budget.max_provider_invocations = 99;
    const resPresupuesto = validarManifiestoCliente(JSON.stringify(conPresupuestoExcesivo));
    expect(resPresupuesto.valido).toBe(false);
    expect(resPresupuesto.errores.some((e) => e.includes('max_provider_invocations'))).toBe(true);
  });
});

describe('Filtrado de misiones', () => {
  const muestra = [
    {
      id: '79e410c6',
      proyecto_id: 'p1',
      proyecto_nombre: 'MVP',
      estado: 'VERIFIED',
      veredicto: 'VERIFIED',
      objetivo: 'toAgentEvents',
    },
    {
      id: '44686513',
      proyecto_id: 'p1',
      proyecto_nombre: 'MVP',
      estado: 'FAILED',
      veredicto: 'FAILED',
      objetivo: 'runInsights',
    },
    {
      id: 'f18d40a2',
      proyecto_id: 'p2',
      proyecto_nombre: 'Sandbox',
      estado: 'RUNNING',
      veredicto: 'EN_CURSO',
      objetivo: 'adaptLiveRun',
    },
  ];

  test('filtra por estado, proyecto y texto', () => {
    expect(filtrarMisiones(muestra, { filtroEstado: 'VERIFIED' })).toHaveLength(1);
    expect(filtrarMisiones(muestra, { filtroEstado: 'EN_CURSO' })).toHaveLength(1);
    expect(filtrarMisiones(muestra, { proyectoId: 'p1' })).toHaveLength(2);
    expect(filtrarMisiones(muestra, { busqueda: 'adaptliverun' })).toHaveLength(1);
  });
});
