import { describe, expect, test } from 'bun:test';
import {
  crearServicioChatCastor,
  esRespuestaConPlan,
  requiereConfirmacionAccion,
  validarContextoChat,
  type InvocadorTauri,
  type RespuestaChatCastor,
} from './chatCastor';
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
      variantes: [{ agente: 'codex', manifiesto: { objective: 'Analizar requisitos' } }],
    },
    {
      id: 'fase-2-plan',
      criterio: 'Definir arquitectura y modelo de datos',
      depende_de: ['fase-1-analisis'],
      variantes: [{ agente: 'codex', manifiesto: { objective: 'Definir plan técnico' } }],
    },
  ],
};

describe('chatCastor: validación de contexto', () => {
  test('acepta contexto completo y limpia espacios', () => {
    const res = validarContextoChat({
      proyecto_id: '  trab-123  ',
      repo: ' /repos/empanadas ',
      base_commit: ' a'.repeat(20).replace(/\s/g, ''),
      test_command: ' bun test ',
      objetivo_id: ' obj-1 ',
    });
    expect(res.ok).toBe(true);
    if (res.ok) {
      expect(res.contexto.proyecto_id).toBe('trab-123');
      expect(res.contexto.repo).toBe('/repos/empanadas');
      expect(res.contexto.test_command).toBe('bun test');
      expect(res.contexto.objetivo_id).toBe('obj-1');
    }
  });

  test('informa exactamente qué campos faltan cuando el contexto está incompleto', () => {
    const res = validarContextoChat({ proyecto_id: 'trab-1' });
    expect(res.ok).toBe(false);
    if (!res.ok) {
      expect(res.faltantes).toEqual(['repositorio (repo)', 'commit base (base_commit)']);
      expect(res.mensaje).toContain('repositorio (repo)');
      expect(res.mensaje).toContain('commit base (base_commit)');
    }
  });
});

describe('chatCastor: servicio con doble de invoke', () => {
  test('invoca chat_castor con mensaje y contexto limpio y devuelve plan construir', async () => {
    const llamadas: Array<{ cmd: string; args?: Record<string, unknown> }> = [];
    const doble: InvocadorTauri = async <T>(cmd: string, args?: Record<string, unknown>) => {
      llamadas.push({ cmd, args });
      const res: RespuestaChatCastor = {
        intencion: 'construir',
        respuesta: 'Preparé un plan de 6 fases para el CRM.',
        plan: PLAN_EJEMPLO,
        objetivo_id: null,
      };
      return res as T;
    };

    const servicio = crearServicioChatCastor(doble);
    const out = await servicio.enviar('  crm para tienda de empanadas  ', {
      proyecto_id: 'trab-empanadas',
      repo: '/tmp/empanadas',
      base_commit: '1'.repeat(40),
    });

    expect(llamadas).toHaveLength(1);
    expect(llamadas[0].cmd).toBe('chat_castor');
    expect(llamadas[0].args).toEqual({
      mensaje: 'crm para tienda de empanadas',
      contexto: {
        proyecto_id: 'trab-empanadas',
        repo: '/tmp/empanadas',
        base_commit: '1'.repeat(40),
      },
    });
    expect(esRespuestaConPlan(out)).toBe(true);
    expect(out.plan?.tareas).toHaveLength(2);
  });

  test('no invoca Tauri si el mensaje está vacío o falta contexto', async () => {
    let invocado = false;
    const doble: InvocadorTauri = async <T>() => {
      invocado = true;
      return {} as T;
    };
    const servicio = crearServicioChatCastor(doble);

    await expect(
      servicio.enviar('   ', { proyecto_id: 't1', repo: '/r', base_commit: 'a'.repeat(40) }),
    ).rejects.toThrow('Escribe un mensaje');

    await expect(
      servicio.enviar('estado', { proyecto_id: 't1' }),
    ).rejects.toThrow('Falta configurar');

    expect(invocado).toBe(false);
  });

  test('marca cancelar como acción que requiere confirmación explícita', () => {
    expect(requiereConfirmacionAccion('cancelar')).toBe(true);
    expect(requiereConfirmacionAccion('estado')).toBe(false);
    expect(requiereConfirmacionAccion('informe')).toBe(false);
    expect(requiereConfirmacionAccion('ayuda')).toBe(false);
  });
});
