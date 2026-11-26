import { expect, test } from 'bun:test';
import { avisosQueRequierenPersona } from './avisosRemotos';
import type { ObjetivoPersistente, TareaObjetivo } from './objetivos';

test('solo estados que necesitan decisión; texto genérico e identificador estable', () => {
  const tarea = (estado: TareaObjetivo['estado']) => ({
    id: 'fase-privada', criterio: '', estado, intentos: 2, intentos_agente: 2,
    intentos_totales: 2, mision: 'm1', depende_de: [], revision_manual: false,
    archivos_aceptacion: [], agentes: [], motivo: 'secreto: /ruta/local/codigo.ts',
  });
  const objetivo = (estado: ObjetivoPersistente['estado'], tareas: TareaObjetivo[]) => ({
    id: 'objetivo-privado', titulo: 'Cliente privado', estado, tareas,
  }) as ObjetivoPersistente;
  const filas = avisosQueRequierenPersona([
    objetivo('en_curso', [tarea('en_curso')]),
    objetivo('esperando_operador', [tarea('esperando_aprobacion')]),
    objetivo('bloqueado', []),
    objetivo('en_curso', [tarea('fallida')]),
  ], 'fde-1');
  expect(filas.map((f) => f.detalle)).toEqual([
    'Una fase espera tu aprobación.',
    'Un objetivo espera tu decisión.',
    'Una fase falló o quedó bloqueada. Revisa cómo continuar.',
  ]);
  expect(avisosQueRequierenPersona([objetivo('bloqueado', [])], 'fde-1')).toEqual([filas[1]]);
  expect(filas.every((f) => f.destinatario_id === 'fde-1' && f.trabajo_id === null && !f.resuelto)).toBe(true);
  expect(JSON.stringify(filas.map(({ titulo, detalle }) => ({ titulo, detalle })))).not.toMatch(/secreto|ruta|codigo|Cliente/);
});
