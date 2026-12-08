import { describe, expect, test } from 'bun:test';
import {
  detectarCicloDependencias,
  etiquetaEstadoObjetivo,
  etiquetaEstadoTarea,
  etiquetaModo,
  requiereAtencionOperador,
  siguientePasoTarea,
  validarManifiestoMision,
  validarNuevoObjetivo,
  validarShaGit,
  type NuevoObjetivoInput,
  type ObjetivoPersistente,
  type TareaObjetivo,
} from './objetivos';

describe('servicio Objetivos: validación de SHA-1 Git', () => {
  test('acepta SHA-1 de 40 caracteres hexadecimales', () => {
    expect(validarShaGit('a1b2c3d4e5f67890123456789abcdef012345678')).toBe(true);
    expect(validarShaGit('0000000000000000000000000000000000000000')).toBe(true);
  });

  test('rechaza SHA-1 inválido', () => {
    expect(validarShaGit('corto')).toBe(false);
    expect(validarShaGit('z'.repeat(40))).toBe(false);
    expect(validarShaGit('a'.repeat(39))).toBe(false);
    expect(validarShaGit('a'.repeat(41))).toBe(false);
  });
});

describe('servicio Objetivos: detección de ciclos en dependencias', () => {
  test('detecta grafo acíclico correctamente', () => {
    const tareas = [
      { id: 't1', depende_de: [] },
      { id: 't2', depende_de: ['t1'] },
      { id: 't3', depende_de: ['t1', 't2'] },
    ];
    const res = detectarCicloDependencias(tareas);
    expect(res.hayCiclo).toBe(false);
  });

  test('detecta auto-dependencia directa', () => {
    const tareas = [{ id: 't1', depende_de: ['t1'] }];
    const res = detectarCicloDependencias(tareas);
    expect(res.hayCiclo).toBe(true);
    expect(res.error).toContain('no puede depender de sí misma');
  });

  test('detecta ciclo circular A -> B -> A', () => {
    const tareas = [
      { id: 'a', depende_de: ['b'] },
      { id: 'b', depende_de: ['a'] },
    ];
    const res = detectarCicloDependencias(tareas);
    expect(res.hayCiclo).toBe(true);
    expect(res.error).toContain('dependencia circular');
  });

  test('detecta dependencia inexistente', () => {
    const tareas = [{ id: 'a', depende_de: ['fantasma'] }];
    const res = detectarCicloDependencias(tareas);
    expect(res.hayCiclo).toBe(true);
    expect(res.error).toContain("no existe en el objetivo");
  });
});

describe('servicio Objetivos: validación de manifiesto S0', () => {
  test('acepta manifiesto válido con schema y asignaciones', () => {
    const manifiesto = {
      schema: 'orchestor.mission/v1',
      project: {
        id: 'p1',
        repo: '/repo',
        base_commit: 'a'.repeat(40),
      },
      objective: 'Implementar funcionalidad',
      authorized_files: ['src/index.js'],
      assignments: [{ agent: 'codex', write_scope: ['src/index.js'] }],
    };
    const res = validarManifiestoMision(manifiesto);
    expect(res.ok).toBe(true);
  });

  test('rechaza manifiesto sin schema correcto', () => {
    const res = validarManifiestoMision({ schema: 'invalido' });
    expect(res.ok).toBe(false);
    expect(res.error).toContain("orchestor.mission/v1");
  });

  test('rechaza manifiesto sin assignments o sin project', () => {
    const res = validarManifiestoMision({
      schema: 'orchestor.mission/v1',
      objective: 'algo',
      authorized_files: [],
      assignments: [],
    });
    expect(res.ok).toBe(false);
  });

  test('acepta claude como implementador y ConfigModelo válido por rol', () => {
    const res = validarManifiestoMision({
      schema: 'orchestor.mission/v1',
      project: { id: 'p1', repo: '/repo', base_commit: 'a'.repeat(40) },
      objective: 'Implementar con claude',
      authorized_files: ['src/index.js'],
      supervisor: 'codex',
      supervisor_config: { modelo: 'gpt-5.4', esfuerzo: 'medium' },
      auditor: 'antigravity',
      auditor_config: { modelo: 'gemini-3.1-pro', esfuerzo: 'high' },
      assignments: [
        {
          id: 'principal',
          agent: 'claude',
          write_scope: ['src/index.js'],
          config: { modelo: 'claude-sonnet-4-6', esfuerzo: 'high' },
        },
      ],
    });
    expect(res.ok).toBe(true);
  });

  test('rechaza parámetros inválidos y permite auditar en una sesión del mismo proveedor', () => {
    const base = {
      schema: 'orchestor.mission/v1',
      project: { id: 'p1', repo: '/repo', base_commit: 'a'.repeat(40) },
      objective: 'Probar validación',
      authorized_files: ['src/index.js'],
      supervisor: 'claude',
      auditor: 'claude',
      assignments: [{ id: 'principal', agent: 'codex', write_scope: ['src/index.js'] }],
    };

    expect(
      validarManifiestoMision({ ...base, supervisor_config: { modelo: '--evil' } }).ok,
    ).toBe(false);
    expect(
      validarManifiestoMision({ ...base, auditor_config: { esfuerzo: 'turbo' } }).ok,
    ).toBe(false);
    expect(
      validarManifiestoMision({ ...base, auditor: 'codex' }).ok,
    ).toBe(true);
  });
});

describe('servicio Objetivos: validación completa de nuevo objetivo', () => {
  function crearObjetivoValido(): NuevoObjetivoInput {
    return {
      solicitud_id: '12345678-1234-4234-8234-123456789abc',
      titulo: 'Objetivo de prueba persistente',
      politica: {
        modo: 'supervisado',
        intentos_por_agente: 3,
        intentos_totales: 6,
        sustituciones: 1,
        estancamiento: 2,
      },
      tareas: [
        {
          id: 'tarea-1',
          criterio: 'La prueba de integración debe pasar.',
          depende_de: [],
          revision_manual: true,
          archivos_aceptacion: ['tests/aceptacion.test.js'],
          variantes: [
            {
              agente: 'codex',
              manifiesto: {
                schema: 'orchestor.mission/v1',
                project: {
                  id: 'demo',
                  repo: '/repo/demo',
                  base_commit: '1'.repeat(40),
                },
                objective: 'Escribir módulo persistente',
                authorized_files: ['src/modulo.js'],
                assignments: [{ agent: 'codex', write_scope: ['src/modulo.js'] }],
              },
            },
          ],
        },
      ],
    };
  }

  test('valida un objetivo bien formado', () => {
    const obj = crearObjetivoValido();
    const res = validarNuevoObjetivo(obj);
    expect(res.ok).toBe(true);
  });

  test('acepta una cuenta opcional y rechaza rutas o identificadores inválidos', () => {
    const obj = crearObjetivoValido();
    obj.cuenta_codex = 'trabajo-2';
    expect(validarNuevoObjetivo(obj).ok).toBe(true);
    for (const id of ['', '../otra', 'a/b', '$(id)', 'a'.repeat(33)]) {
      obj.cuenta_codex = id;
      expect(validarNuevoObjetivo(obj).error).toContain('cuenta de Codex');
    }
    delete obj.cuenta_codex;
    expect(validarNuevoObjetivo(obj).ok).toBe(true);
  });

  test('rechaza solicitud_id inválido', () => {
    const obj = crearObjetivoValido();
    obj.solicitud_id = 'no-es-uuid';
    const res = validarNuevoObjetivo(obj);
    expect(res.ok).toBe(false);
    expect(res.error).toContain('UUID');
  });

  test('rechaza título vacío o demasiado largo', () => {
    const obj = crearObjetivoValido();
    obj.titulo = '';
    expect(validarNuevoObjetivo(obj).ok).toBe(false);
    obj.titulo = 'x'.repeat(201);
    expect(validarNuevoObjetivo(obj).ok).toBe(false);
  });

  test('rechaza política con límites incongruentes', () => {
    const obj = crearObjetivoValido();
    obj.politica.intentos_totales = 0;
    expect(validarNuevoObjetivo(obj).ok).toBe(false);

    obj.politica.intentos_totales = 3;
    obj.politica.intentos_por_agente = 5;
    expect(validarNuevoObjetivo(obj).ok).toBe(false);
  });

  test('rechaza agente no soportado', () => {
    const obj = crearObjetivoValido();
    obj.tareas[0].variantes[0].agente = 'robot_invalido';
    const res = validarNuevoObjetivo(obj);
    expect(res.ok).toBe(false);
    expect(res.error).toContain('agente no soportado');
  });

  test('rechaza archivo de aceptación dentro del alcance de escritura', () => {
    const obj = crearObjetivoValido();
    obj.tareas[0].archivos_aceptacion = ['tests/aceptacion.test.js'];
    const man = obj.tareas[0].variantes[0].manifiesto as {
      authorized_files: string[];
      assignments: Array<{ write_scope: string[] }>;
    };
    man.authorized_files.push('tests/aceptacion.test.js');

    const res = validarNuevoObjetivo(obj);
    expect(res.ok).toBe(false);
    expect(res.error).toContain('no puede estar en el alcance de escritura');
  });
});

describe('servicio Objetivos: mapeo de estados y operador humano', () => {
  test('etiqueta estados de objetivo en español neutro', () => {
    expect(etiquetaEstadoObjetivo('pausado')).toBe('En pausa');
    expect(etiquetaEstadoObjetivo('en_curso')).toBe('En ejecución');
    expect(etiquetaEstadoObjetivo('esperando_operador')).toBe('Requiere operador');
    expect(etiquetaEstadoObjetivo('verificado')).toBe('Verificado');
    expect(etiquetaEstadoObjetivo('bloqueado')).toBe('Bloqueado');
  });

  test('etiqueta estados de tarea en español neutro', () => {
    expect(etiquetaEstadoTarea('pendiente')).toBe('Pendiente');
    expect(etiquetaEstadoTarea('esperando_aprobacion')).toBe('Esperando aprobación');
    expect(etiquetaEstadoTarea('verificada')).toBe('Verificada (PASS)');
    expect(etiquetaEstadoTarea('bloqueada')).toBe('Bloqueada (Recuperación)');
  });

  test('etiqueta modos de política', () => {
    expect(etiquetaModo('supervisado')).toContain('Supervisado');
    expect(etiquetaModo('semiautonomo')).toContain('Semiautónomo');
    expect(etiquetaModo('autonomo_controlado')).toContain('Autónomo controlado');
  });

  test('detecta cuando un objetivo requiere atención del operador', () => {
    const baseObj: ObjetivoPersistente = {
      id: 'o-1',
      titulo: 'Test',
      estado: 'en_curso',
      politica: {
        modo: 'supervisado',
        intentos_por_agente: 3,
        intentos_totales: 6,
        sustituciones: 0,
        estancamiento: 2,
      },
      tareas: [
        {
          id: 't-1',
          criterio: 'ok',
          estado: 'pendiente',
          intentos: 1,
          intentos_agente: 1,
          intentos_totales: 6,
          depende_de: [],
          revision_manual: false,
          archivos_aceptacion: [],
          agentes: ['codex'],
          motivo: '',
        },
      ],
      avisos: [],
      creado_en: '2026-11-20T00:00:00Z',
      pausado: false,
      cancelado: false,
      vencido: false,
      invocaciones_reservadas: 0,
      revision_plan: 0,
    };

    expect(requiereAtencionOperador(baseObj)).toBe(false);

    baseObj.estado = 'esperando_operador';
    expect(requiereAtencionOperador(baseObj)).toBe(true);

    baseObj.estado = 'en_curso';
    baseObj.tareas[0].estado = 'esperando_aprobacion';
    expect(requiereAtencionOperador(baseObj)).toBe(true);

    baseObj.tareas[0].estado = 'bloqueada';
    expect(requiereAtencionOperador(baseObj)).toBe(true);
  });

  test('genera guía de siguiente paso para la tarea', () => {
    const tBloqueada: TareaObjetivo = {
      id: 't-b',
      criterio: 'crit',
      estado: 'bloqueada',
      intentos: 1,
      intentos_agente: 1,
      intentos_totales: 6,
      depende_de: [],
      revision_manual: false,
      archivos_aceptacion: [],
      agentes: ['codex'],
      motivo: 'Cierre forzado en vuelo',
    };
    expect(siguientePasoTarea(tBloqueada, 6)).toContain('revisión de recuperación');

    const tEspera: TareaObjetivo = {
      ...tBloqueada,
      estado: 'esperando_aprobacion',
      diagnostico: 'pruebas',
    };
    expect(siguientePasoTarea(tEspera, 6)).toContain('pruebas fallidas');

    const tConDeps: TareaObjetivo = {
      ...tBloqueada,
      estado: 'pendiente',
      intentos: 0,
      depende_de: ['t-previa'],
      base_integrada: null,
    };
    expect(siguientePasoTarea(tConDeps, 6)).toContain('confirmar la base Git integrada');
  });

  test('prepararReversion valida formato SHA-1 del candidato', async () => {
    const { servicioObjetivos } = await import('./objetivos');
    await expect(
      servicioObjetivos.prepararReversion('obj-1', 'tarea-1', 'no-es-sha'),
    ).rejects.toThrow('SHA-1 válido');
  });

  test('confirmarIntegracion valida formato SHA-1 de base_commit', async () => {
    const { servicioObjetivos } = await import('./objetivos');
    await expect(
      servicioObjetivos.confirmarIntegracion('obj-1', 'tarea-1', 'corto'),
    ).rejects.toThrow('SHA-1 válido');
  });
});
