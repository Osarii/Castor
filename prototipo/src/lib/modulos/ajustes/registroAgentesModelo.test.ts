import { expect, test } from 'bun:test';
import { accesoAgente, camposConfiguracion, capacidadesAgente, cuentaRegresivaCuota, agruparFilasAgentes, gruposAgentes, historialAgentes, iconoHistorial, perfilAgente, presentarAgente, seleccionarAgente } from './registroAgentesModelo';
import { fuenteAgenteSeleccionada } from '$lib/shell/armazonModelo';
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

test('selecciona por ID aunque el trabajo cambie de grupo y orden', () => {
  const otra = presentarAgente({ ...cli, id: 'antigravity' }, accesoAgente(cli));
  const trabajo = { nombre: 'Codex', proyecto: 'Generador', etapa: 'Implementar', mision: 'm1',
    fase: { numero: 2, texto: 'Fase 2 de 3', destino: ['p', 't', 'f'] as const } };
  const activa = presentarAgente(cli, accesoAgente(cli), { estado: 'Trabajando', actividad: [trabajo] });
  const reposo = presentarAgente(cli, accesoAgente(cli));
  expect(Object.keys(gruposAgentes)[0]).toBe('trabajando');
  expect(activa).toMatchObject({ grupo: 'trabajando', actividad: [trabajo] });
  expect(seleccionarAgente([otra, activa], 'codex')).toBe(activa);
  expect(seleccionarAgente([reposo, otra], 'codex')).toBe(reposo);
  expect(seleccionarAgente([otra], 'codex')).toBeUndefined();
  expect(fuenteAgenteSeleccionada(true, 'codex', [otra, activa])).toBe('agente:codex');
  expect(fuenteAgenteSeleccionada(true, 'codex', [otra])).toBe('agentes');
});

test('omite las propiedades técnicas que el agente no informó', () => {
  const fila = presentarAgente(cli, accesoAgente(cli));
  expect(camposConfiguracion(fila, { ruta: '/bin/codex', version: null }, [], [''])).toEqual([
    ['Ejecutable', '/bin/codex'],
    ['Capacidades en Quimera', capacidadesAgente(fila)],
  ]);
});

test('el historial atribuye por recibo, omite corridas activas y conserva el resultado', () => {
  const corrida = { run_id: 'm1', objetivo_id: 't', objetivo_titulo: 'Generador',
    fase: 'Fase 2', fecha: 1, en_curso: false,
    recibos: [{ agent: 'codex', role: 'implementer', modelo: 'gpt', fecha_ms: 900, exit_code: 0 },
      { agent: 'antigravity', role: 'auditor', exit_code: 1 }] };
  const historial = historialAgentes([corrida, { ...corrida, run_id: 'm2', en_curso: true }], []);
  expect(historial.get('codex')).toMatchObject([{ id: 'm1', fecha: 900, resultado: 'Terminó', modelo: 'gpt' }]);
  expect(historial.get('agy')).toMatchObject([{ id: 'm1', resultado: 'Con errores' }]);
});

test('el historial conserva las cinco corridas más recientes y el modelo del recibo con fecha más nueva', () => {
  const filas = [7, 2, 1, 9, 5, 4, 6].map(n => ({
    run_id: `m${n}`, objetivo_id: null, objetivo_titulo: 'Proyecto', fase: null, fecha: n, en_curso: false,
    recibos: [
      { agent: 'codex', role: 'auditor', modelo: 'modelo más reciente', fecha_ms: n * 1000, exit_code: 0 },
      { agent: 'codex', role: 'implementer', modelo: 'modelo anterior', fecha_ms: n * 1000 - 100, exit_code: 0 },
    ],
  }));
  const corridas = historialAgentes(filas, []).get('codex');
  expect(corridas?.map(c => c.id)).toEqual(['m9', 'm7', 'm6', 'm5', 'm4']);
  expect(corridas?.[0].modelo).toBe('modelo más reciente');
});

test('el indicador de trabajo se detiene cuando la lectura pierde vigencia o la corrida termina', () => {
  const acceso = accesoAgente(cli);
  const trabajo = { estado: 'Trabajando' as const, actividad: [{ nombre: 'Codex', proyecto: 'Proyecto' }] };
  expect(presentarAgente(cli, acceso, trabajo, true).grupo).toBe('trabajando');
  expect(presentarAgente(cli, acceso, trabajo, false)).toMatchObject({ grupo: 'listos', estado: 'Requiere atención', actividad: undefined });
  expect(presentarAgente(cli, acceso, undefined, true)).toMatchObject({ grupo: 'listos', estado: 'En reposo', actividad: undefined });
});

test('la cuenta regresiva usa la marca real y distingue la cuota vigente de la caducada', () => {
  const ahora = Date.parse('2026-12-09T10:00:00Z');
  expect(cuentaRegresivaCuota(0, ahora + 3_661_000, ahora)).toBe('01:01:01');
  expect(cuentaRegresivaCuota(0, ahora + 99, ahora)).toBe('00:00:01');
  expect(cuentaRegresivaCuota(0, ahora, ahora)).toBeUndefined();
  expect(cuentaRegresivaCuota(0, null, ahora)).toBeUndefined();
  expect(cuentaRegresivaCuota(0, Number.NaN, ahora)).toBeUndefined();
  expect(cuentaRegresivaCuota(1, ahora + 1000, ahora)).toBeUndefined();
});

test('los hitos usan sus propios iconos', () => {
  expect(['Terminó', 'Con errores', 'Cuota agotada', 'Registrada'].map(iconoHistorial)).toEqual(['hecho', 'alerta', 'reloj', 'onda']);
});

test('la vista deja las llaves ausentes en servicios y muestra acceso válido o errores en su sección', () => {
  const ausente = presentarAgente(remoto, accesoAgente(remoto, undefined, true));
  const invalida = presentarAgente(remoto, accesoAgente(remoto, { ...llave, estado: 'invalida' }));
  const lista = presentarAgente(remoto, accesoAgente(remoto, llave));
  const trabajando = presentarAgente(cli, accesoAgente(cli), { estado: 'Trabajando' });
  expect(agruparFilasAgentes([ausente, invalida, lista, trabajando])).toMatchObject({
    api: [ausente], pendientes: [invalida], listos: [lista], trabajando: [trabajando], ausentes: [],
  });
});
