import { expect, test } from 'bun:test';
import type { EstadoTarjeta } from '$lib/estado/tareasModelo';
import type { TareaObjetivo } from '$lib/modulos/persistente/contrato';
import { contarTareas, faseViva, filtrarTareas, motivoLegible, mostrarCriterio, paginaTablero } from './tableroModelo';

test('limita las filas montadas a una página y ajusta la página al reducirse el resultado', () => {
  const ids = Array.from({ length: 81 }, (_, i) => i);
  expect(paginaTablero(ids, 1)).toEqual({ actual: 1, cantidad: 3, filas: ids.slice(40, 80) });
  expect(paginaTablero(ids, 2)).toEqual({ actual: 2, cantidad: 3, filas: [80] });
  expect(paginaTablero(ids.slice(0, 2), 2)).toEqual({ actual: 0, cantidad: 1, filas: [0, 1] });
  expect(paginaTablero([], 2)).toEqual({ actual: 0, cantidad: 1, filas: [] });
});

test('cuenta por estado y filtra sin perder las tareas con error al quitar el filtro', () => {
  const tareas: { id: string; estado: EstadoTarjeta }[] = [
    { id: 'a', estado: 'necesita' },
    { id: 'b', estado: 'trabajando' },
    { id: 'c', estado: 'necesita' },
    { id: 'd', estado: 'error' },
  ];
  expect(contarTareas(tareas)).toEqual({ necesita: 2, trabajando: 1, hecha: 0, error: 1, dormida: 0 });
  expect(filtrarTareas(tareas, 'necesita').map(t => t.id)).toEqual(['a', 'c']);
  expect(filtrarTareas(tareas, 'hecha')).toEqual([]);
  expect(filtrarTareas(tareas, null)).toEqual(tareas);
});

const fase = (estado: TareaObjetivo['estado'], revision_manual = false, intentos = 0) => ({ estado, revision_manual, intentos });

test('destaca la fase activa, la que requiere revisión o la que falló', () => {
  const fases = [fase('verificada'), fase('en_curso'), fase('esperando_aprobacion'), fase('fallida')];
  expect(faseViva(fases, 'trabajando')).toBe(1);
  expect(faseViva(fases, 'necesita')).toBe(2);
  expect(faseViva(fases, 'error')).toBe(3);
  expect(faseViva(fases, 'dormida')).toBe(-1);
  expect(faseViva([], 'necesita')).toBe(-1);
});

test('una fase pendiente solo se destaca para revisión manual antes del primer intento', () => {
  const fases = [fase('pendiente'), fase('pendiente', true, 1), fase('pendiente', true)];
  expect(faseViva(fases, 'necesita')).toBe(2);
});

test('traduce códigos del motor aunque estén envueltos o repetidos', () => {
  expect(motivoLegible('BLOCKED: AUDIT_DIFF_TRUNCADO: AUDIT_DIFF_TRUNCADO: 245116 caracteres en 51 archivos; el parche de package-lock.json tiene 32768 caracteres'))
    .toBe('La revisión no pudo leer todos los cambios: package-lock.json es demasiado grande.');
  expect(motivoLegible('AUDIT_DIFF_TRUNCADO: una carpeta/datos.json (32768 caracteres): el parche ya viene truncado'))
    .toBe('La revisión no pudo leer todos los cambios: una carpeta/datos.json es demasiado grande.');
  expect(motivoLegible('FAILED: IMPLEMENTER_NO_CHANGES')).toBe('El agente terminó sin guardar cambios.');
  expect(motivoLegible('BLOCKED: SCOPE_VIOLATION: cambio inesperado')).toBe('La fase cambió archivos fuera del alcance aprobado.');
  expect(motivoLegible('BLOCKED: AUDITOR_BLOCK: AUDIT_DIFF_TRUNCADO')).toBe('La revisión no pudo leer todos los cambios porque superan el tamaño permitido.');
  expect(motivoLegible('BLOQUEO: presupuesto de invocaciones agotado')).toBe('Se agotó la cuota de la tarea.');
  expect(motivoLegible('FAILED: ERROR_DESCONOCIDO')).toBe('No se pudo completar la fase.');
  expect(motivoLegible('AUDIT_BUDGET_EXHAUSTED')).toBe('Se agotó la cuota reservada para revisar los cambios.');
  expect(motivoLegible('BLOCKED: BLOCKED: ERROR_DESCONOCIDO')).toBe('La fase quedó bloqueada.');
  expect(motivoLegible('ERROR_DESCONOCIDO: detalle interno')).toBe('Hay información adicional sobre esta fase.');
  expect(motivoLegible('   ')).toBe('');
});

test('oculta el criterio repetido y deja visible el que añade requisitos', () => {
  expect(mostrarCriterio('Revisar la configuración', '  REVISAR la configuracion. ')).toBe(false);
  expect(mostrarCriterio('Revisar la configuración', 'Criterio de aceptación: revisar la configuración.')).toBe(false);
  expect(mostrarCriterio('Actualizar el formulario para aceptar pagos con tarjeta y transferencias…', 'Actualizar el formulario para aceptar pagos con tarjeta y transferencias bancarias.')).toBe(false);
  expect(mostrarCriterio('Actualizar el formulario', 'Actualizar el formulario para aceptar cheques.')).toBe(true);
  expect(mostrarCriterio('Actualizar el formulario', 'Actualizar el formulario para aceptar efectivo.')).toBe(true);
  expect(mostrarCriterio('Actualizar el formulario…', 'Actualizar el formulario para aceptar efectivo.')).toBe(true);
  expect(mostrarCriterio('Tarea', '')).toBe(false);
});
