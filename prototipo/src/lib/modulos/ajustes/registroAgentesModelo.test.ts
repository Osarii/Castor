import { expect, test } from 'bun:test';
import { accesoAgente, capacidadesAgente, perfilAgente, presentarAgente } from './registroAgentesModelo';
import type { EstadoAgente, LlaveAgente } from '$lib/servicios/registroAgentes';

const cli: EstadoAgente = {
  id: 'codex', nombre: 'Codex', instalado: true, estado_sesion: 'sesion_activa',
  lee: true, escribe: true, sandbox: true, recibos: true, planifica: true, api: false,
};
const remoto = { ...cli, id: 'deepseek', api: true, instalado: false, escribe: false, sandbox: false };
const llave: LlaveAgente = { proveedor: 'deepseek', estado: 'valida', modo: 'api_key', ultimos: '1234' };

test('agrupa por instalación y acceso con una acción concreta', () => {
  for (const [agente, grupo, accion] of [
    [cli, 'listos', 'probar'],
    [{ ...cli, estado_sesion: 'sin_sesion' }, 'pendientes', 'sesion'],
    [{ ...cli, estado_sesion: 'no_comprobable' }, 'pendientes', 'comprobar'],
    [{ ...cli, estado_sesion: 'error_de_ejecucion' }, 'pendientes', 'comprobar'],
    [{ ...cli, id: 'opencode', planifica: false }, 'pendientes', undefined],
    [{ ...cli, instalado: false }, 'ausentes', 'instalar'],
    [{ ...cli, id: 'personalizado', instalado: false }, 'ausentes', 'configurar'],
    [{ ...cli, id: 'gemini', estado_sesion: 'no_comprobable' }, 'pendientes', 'llave'],
    [remoto, 'api', 'llave'],
  ] as const) {
    const fila = presentarAgente(agente, accesoAgente(agente, undefined, true));
    expect(fila.grupo).toBe(grupo);
    expect(fila.accion).toBe(accion);
  }
});

test('distingue llave ausente, desactivada, inválida y válida', () => {
  expect(accesoAgente(remoto).accion).toBe('comprobar');
  expect(accesoAgente(remoto, { ...llave, modo: 'suscripcion' }).accion).toBe('activar');
  expect(accesoAgente(remoto, { ...llave, estado: 'invalida' }).accion).toBe('reemplazar');
  expect(accesoAgente(remoto, { ...llave, estado: 'sin_probar' }).accion).toBe('comprobar');
  expect(accesoAgente(remoto, llave)).toEqual({ activo: true, accion: 'probar' });
  expect(accesoAgente(cli, { ...llave, estado: 'invalida', modo: 'automatico' }).activo).toBe(true);
  expect(accesoAgente({ ...cli, id: 'gemini' }, { ...llave, modo: 'suscripcion' }).accion).toBe('activar');
});

test('la actividad y el bloqueo del motor tienen prioridad sobre el acceso', () => {
  const acceso = accesoAgente(cli);
  expect(presentarAgente(cli, acceso)).toMatchObject({ estado: 'En reposo' });
  expect(presentarAgente(cli, acceso, undefined, false)).toMatchObject({ estado: 'Requiere atención', motivo: 'Actividad sin comprobar' });
  const actividad = [{ nombre: 'Codex', proyecto: 'Proyecto' }];
  expect(presentarAgente(cli, acceso, { estado: 'Trabajando', actividad, subtitulo: 'Proyecto', modelo: 'Modelo' }))
    .toMatchObject({ estado: 'Trabajando', actividad, subtitulo: 'Proyecto', motivo: undefined, modelo: 'Modelo' });
  expect(presentarAgente(cli, acceso, { estado: 'Requiere atención', motivo: 'Cuota agotada' }))
    .toMatchObject({ estado: 'Requiere atención', motivo: 'Cuota agotada' });
});

test('el servicio local depende de la respuesta de Ollama', () => {
  const ollama = { ...cli, id: 'ollama' };
  expect(accesoAgente(ollama).accion).toBe('comprobar');
  expect(accesoAgente(ollama, undefined, false, false).motivo).toBe('No se pudo conectar con Ollama');
  expect(accesoAgente(ollama, undefined, false, true)).toEqual({ activo: true, accion: 'probar' });
});

test('las capacidades se derivan de los permisos del registro', () => {
  expect(capacidadesAgente(cli)).toBe('Implementar cambios\nAuditar resultados\nPlanificar tareas\nTrabajar en un entorno aislado');
  expect(capacidadesAgente(remoto)).toBe('Auditar resultados\nPlanificar tareas');
  expect(capacidadesAgente({ ...cli, id: 'personalizado', lee: false, escribe: false, sandbox: false, planifica: false }))
    .toBe('Usar la terminal interactiva');
});

test('usa el perfil preferido solo si tiene sesión comprobada', () => {
  const predeterminada = { id: 'predeterminada', nombre: 'Predeterminada', ruta: '', detalle: '',
    sesion_iniciada: true, elegida: false, predeterminada: true };
  const otra = { ...predeterminada, id: 'trabajo', elegida: true, predeterminada: false };
  expect(perfilAgente([predeterminada, otra])?.id).toBe('trabajo');
  expect(perfilAgente([predeterminada, { ...otra, sesion_iniciada: false }])?.id).toBe('predeterminada');
  expect(perfilAgente()).toBeUndefined();
});
