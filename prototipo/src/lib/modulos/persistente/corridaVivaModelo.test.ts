import { expect, test } from 'bun:test';
import { actualizarAgentes } from '../hoy/hoyModelo';
import { presentarCorridaViva } from './corridaVivaModelo';
import { aliasAgente } from '$lib/shell/armazonModelo';
import type { PasoVivoCorrida } from '$lib/servicios/vistaFases';

const supervisor = { tipo: 'invocacion', agente: 'claude', rol: 'supervisor', inicio_ms: 1000 } satisfies PasoVivoCorrida;

test('muestra la etapa actual y la duración incluso sin salida de la invocación', () => {
  expect(presentarCorridaViva({ paso_vivo: supervisor }, 13_000)).toEqual({
    mensaje: 'Claude (supervisor) está preparando el plan', tiempo: '0:12', silencio: undefined,
  });
  const codex = { ...supervisor, agente: 'codex', rol: 'implementer' };
  expect(presentarCorridaViva({ paso_vivo: codex, ultimo_evento_ms: 220_000 }, 221_000)).toMatchObject({
    mensaje: 'Codex está implementando', tiempo: '3:40', silencio: undefined,
  });
  expect(presentarCorridaViva(undefined, 250_000)).toEqual({
    mensaje: 'Sin paso activo informado por el motor', tiempo: undefined, silencio: undefined,
  });
});

test('el aviso empieza a los 90 segundos y se reinicia con cualquier evento o un paso nuevo', () => {
  expect(presentarCorridaViva({ paso_vivo: supervisor }, 90_999).silencio).toBeUndefined();
  expect(presentarCorridaViva({ paso_vivo: supervisor }, 91_000).silencio).toBe('1:30');
  expect(presentarCorridaViva({ paso_vivo: supervisor, ultimo_evento_ms: 91_000 }, 91_000).silencio).toBeUndefined();
  expect(presentarCorridaViva({ paso_vivo: null, ultimo_evento_ms: 1000 }, 92_000).silencio).toBe('1:31');
  expect(presentarCorridaViva({ paso_vivo: { ...supervisor, inicio_ms: 92_000 }, ultimo_evento_ms: 1000 }, 92_000).silencio).toBeUndefined();
});

test('la barra y las fuentes cuentan el agente sin salida y lo retiran al cerrar o preparar', () => {
  const activos = actualizarAgentes(new Map(), [], supervisor);
  expect([...activos.values()]).toEqual([{ nombre: 'Claude', rol: 'supervisor' }]);
  expect(actualizarAgentes(activos, [], supervisor)).toBe(activos);
  expect(actualizarAgentes(activos, [], null).size).toBe(0);
  const personalizado = actualizarAgentes(activos, [], { ...supervisor, agente: 'personalizado' });
  expect([...personalizado.values()].map(a => aliasAgente(a.nombre))).toEqual(['personalizado']);
  const preparacion = { tipo: 'dependencias', agente: null, rol: null, inicio_ms: 1_000 };
  expect(actualizarAgentes(activos, [], preparacion).size).toBe(0);
  expect(presentarCorridaViva({ paso_vivo: preparacion }, 4_000)).toMatchObject({ mensaje: 'Instalando las dependencias', tiempo: '0:03' });
  expect(presentarCorridaViva({ paso_vivo: { ...preparacion, tipo: 'captura_antes' } }, 4_000).mensaje).toBe('Tomando la captura inicial');
  expect(presentarCorridaViva({ paso_vivo: { ...preparacion, tipo: 'copia' } }, 4_000).mensaje).toBe('Preparando la copia de trabajo');
});
