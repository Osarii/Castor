import { describe, expect, test } from 'bun:test';
import {
  crearServicioChatQuimera,
  esMensajeControl,
  esRespuestaConPlan,
  parsearListaRutas,
  requiereConfirmacionAccion,
  validarContextoChat,
  validarRutasAlcance,
  type InvocadorTauri,
  type RespuestaChatQuimera,
} from './chatQuimera';
import type { NuevoObjetivoInput } from './objetivos';

const PLAN_EJEMPLO: NuevoObjetivoInput = {
  solicitud_id: '00000000-0000-4000-8000-000000000001',
  titulo: 'CRM para tienda de empanadas',
  politica: {
    modo: 'semiautonomo',
    intentos_por_agente: 3,
    intentos_totales: 6,
    sustituciones: 1,
    estancamiento: 2,
  },
  tareas: [
    {
      id: 'fase-1-analisis',
      criterio: 'Analizar requisitos del CRM de pedidos y clientes',
      depende_de: [],
      variantes: [
        {
          agente: 'codex',
          manifiesto: {
            objective: 'Analizar requisitos',
            authorized_files: ['docs/fases/analisis.md'],
          },
        },
      ],
    },
    {
      id: 'fase-2-plan',
      criterio: 'Definir arquitectura y modelo de datos',
      depende_de: ['fase-1-analisis'],
      variantes: [
        {
          agente: 'codex',
          manifiesto: {
            objective: 'Definir plan técnico',
            authorized_files: ['docs/fases/plan.md'],
          },
        },
      ],
    },
  ],
};

describe('chatQuimera: validación de contexto y rutas de alcance', () => {
  test('acepta contexto completo con rutas válidas y limpia espacios', () => {
    const res = validarContextoChat(
      {
        proyecto_id: '  trab-123  ',
        repo: ' /repos/empanadas ',
        base_commit: 'a'.repeat(40),
        archivos_codigo: ['  src/crm/clientes.ts  '],
        archivos_pruebas: ['  tests/crm/clientes.test.ts  '],
        carpeta_docs: ' docs/fases/ ',
        test_command: ' bun test ',
        objetivo_id: ' obj-1 ',
      },
      true,
    );
    expect(res.ok).toBe(true);
    if (res.ok) {
      expect(res.contexto.proyecto_id).toBe('trab-123');
      expect(res.contexto.repo).toBe('/repos/empanadas');
      expect(res.contexto.archivos_codigo).toEqual(['src/crm/clientes.ts']);
      expect(res.contexto.archivos_pruebas).toEqual(['tests/crm/clientes.test.ts']);
      expect(res.contexto.carpeta_docs).toBe('docs/fases');
      expect(res.contexto.test_command).toBe('bun test');
      expect(res.contexto.objetivo_id).toBe('obj-1');
    }
  });

  test('informa exactamente qué campos faltan cuando el contexto está incompleto', () => {
    const res = validarContextoChat({ proyecto_id: 'trab-1' }, false);
    expect(res.ok).toBe(false);
    if (!res.ok) {
      expect(res.faltantes).toEqual(['repositorio (repo)']);
      expect(res.mensaje).toContain('repositorio (repo)');
    }
  });

  test('informa repositorio y commit base como faltantes cuando se exige alcance', () => {
    const res = validarContextoChat({ proyecto_id: 'trab-1' }, true);
    expect(res.ok).toBe(false);
    if (!res.ok) {
      expect(res.faltantes).toEqual(['repositorio (repo)', 'commit base (base_commit)']);
      expect(res.mensaje).toContain('repositorio (repo)');
      expect(res.mensaje).toContain('commit base (base_commit)');
    }
  });

  test('rechaza listas vacías cuando se exige alcance (construir)', () => {
    const res = validarRutasAlcance({
      archivos_codigo: [],
      archivos_pruebas: [],
      exigirListas: true,
    });
    expect(res.ok).toBe(false);
    expect(res.errores.some((e) => e.includes('Archivos de código'))).toBe(true);
    expect(res.errores.some((e) => e.includes('Archivos de pruebas'))).toBe(true);
  });

  test('rechaza rutas con .., absolutas y con comodines', () => {
    const res = validarRutasAlcance({
      archivos_codigo: [
        '../secreto.ts',
        '/etc/passwd',
        'src/*.ts',
        'scripts/build.ts',
      ],
      archivos_pruebas: ['tests/ok.test.ts'],
      carpeta_docs: 'otro/docs',
      exigirListas: true,
    });
    expect(res.ok).toBe(false);
    expect(res.errores.some((e) => e.includes('..'))).toBe(true);
    expect(res.errores.some((e) => e.includes('relativa'))).toBe(true);
    expect(res.errores.some((e) => e.includes('comodines'))).toBe(true);

    expect(res.errores.some((e) => e.includes('dentro de docs/'))).toBe(true);
  });

  test('rechaza cuando la misma ruta aparece en código y en pruebas', () => {
    const res = validarRutasAlcance({
      archivos_codigo: ['src/app.ts'],
      archivos_pruebas: ['src/app.ts'],
      exigirListas: true,
    });
    expect(res.ok).toBe(false);
    expect(res.errores[0]).toContain('misma ruta en código y en pruebas');
  });

  test('parsearListaRutas limpia vacíos y elimina duplicados', () => {
    expect(parsearListaRutas('  src/a.ts \n\n src/b.ts\nsrc/a.ts  ')).toEqual([
      'src/a.ts',
      'src/b.ts',
    ]);
  });

  test('distingue frases de control de peticiones de construcción', () => {
    expect(esMensajeControl('estado')).toBe(true);
    expect(esMensajeControl('informe')).toBe(true);
    expect(esMensajeControl('pausar')).toBe(true);
    expect(esMensajeControl('cancelar')).toBe(true);
    expect(esMensajeControl('ayuda')).toBe(true);
    expect(esMensajeControl('sigue')).toBe(true);
    expect(esMensajeControl('continúa')).toBe(true);
    expect(esMensajeControl('estado de cuenta para clientes')).toBe(false);
    expect(esMensajeControl('crm para tienda de empanadas')).toBe(false);
  });
});

describe('chatQuimera: servicio con doble de invoke', () => {
  test('invoca chat_quimera con mensaje, rutas de alcance y devuelve plan construir', async () => {
    const llamadas: Array<{ cmd: string; args?: Record<string, unknown> }> = [];
    const doble: InvocadorTauri = async <T>(cmd: string, args?: Record<string, unknown>) => {
      llamadas.push({ cmd, args });
      const res: RespuestaChatQuimera = {
        intencion: 'construir',
        respuesta: 'Preparé un plan de 6 fases para el CRM.',
        plan: PLAN_EJEMPLO,
        objetivo_id: null,
      };
      return res as T;
    };

    const servicio = crearServicioChatQuimera(doble);
    const out = await servicio.enviar('  crm para tienda de empanadas  ', {
      proyecto_id: 'trab-empanadas',
      repo: '/tmp/empanadas',
      base_commit: '1'.repeat(40),
      archivos_codigo: ['src/crm.ts'],
      archivos_pruebas: ['tests/crm.test.ts'],
      carpeta_docs: 'docs/fases',
      test_command: 'bun test',
    });

    expect(llamadas).toHaveLength(1);
    expect(llamadas[0].cmd).toBe('chat_quimera');
    expect(llamadas[0].args).toEqual({
      mensaje: 'crm para tienda de empanadas',
      contexto: {
        proyecto_id: 'trab-empanadas',
        repo: '/tmp/empanadas',
        base_commit: '1'.repeat(40),
        archivos_codigo: ['src/crm.ts'],
        archivos_pruebas: ['tests/crm.test.ts'],
        carpeta_docs: 'docs/fases',
        test_command: 'bun test',
      },
    });
    expect(esRespuestaConPlan(out)).toBe(true);
    expect(out.plan?.tareas).toHaveLength(2);
  });

  test('permite enviar controles sin archivos_codigo ni archivos_pruebas', async () => {
    let invocado = false;
    const doble: InvocadorTauri = async <T>() => {
      invocado = true;
      return {
        intencion: 'estado',
        respuesta: 'Objetivo en curso.',
        plan: null,
        objetivo_id: 'obj-1',
      } as T;
    };

    const servicio = crearServicioChatQuimera(doble);
    const out = await servicio.enviar('estado', {
      proyecto_id: 'trab-1',
      repo: '/tmp/repo',
      base_commit: '1'.repeat(40),
      objetivo_id: 'obj-1',
    });
    expect(invocado).toBe(true);
    expect(out.intencion).toBe('estado');
  });

  test('bloquea construir si faltan archivos_codigo o archivos_pruebas antes de invocar Tauri', async () => {
    let invocado = false;
    const doble: InvocadorTauri = async <T>() => {
      invocado = true;
      return {} as T;
    };
    const servicio = crearServicioChatQuimera(doble);

    await expect(
      servicio.enviar('crm para tienda de empanadas', {
        proyecto_id: 't1',
        repo: '/r',
        base_commit: 'a'.repeat(40),
      }),
    ).rejects.toThrow('Archivos de código');

    expect(invocado).toBe(false);
  });

  test('marca cancelar como acción que requiere confirmación explícita', () => {
    expect(requiereConfirmacionAccion('cancelar')).toBe(true);
    expect(requiereConfirmacionAccion('continuar')).toBe(true);
    expect(requiereConfirmacionAccion('estado')).toBe(false);
    expect(requiereConfirmacionAccion('informe')).toBe(false);
    expect(requiereConfirmacionAccion('ayuda')).toBe(false);
  });
});

test('admite archivos en la raíz y otras carpetas del proyecto', () => {
  const res = validarRutasAlcance({ archivos_codigo: ['index.html', 'package.json', 'scripts/build.ts'], archivos_pruebas: ['tests/ok.test.ts'], exigirListas: true });
  expect(res.ok).toBe(true);
});
