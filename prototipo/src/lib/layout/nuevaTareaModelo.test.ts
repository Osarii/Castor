import { expect, test } from 'bun:test';
import {
  etiquetaBotonPrincipal,
  pasoActualNuevaTarea,
  principalDeshabilitadoNuevaTarea,
  queFaltaNuevaTarea,
  type DatosNuevaTarea,
} from './nuevaTareaModelo';

function base(parcial: Partial<DatosNuevaTarea> = {}): DatosNuevaTarea {
  return {
    crearProyecto: true,
    proyectoId: '',
    titulo: 'Agenda de citas',
    repo: '/tmp/agenda',
    criterio: 'Crear un calendario con recordatorios locales.',
    estadoCarpeta: 'repositorio',
    deteccion: 'lista',
    faltaPlan: '',
    planListo: false,
    planificando: false,
    creando: false,
    puedePlanificar: true,
    puedeCrear: false,
    ...parcial,
  };
}

test('indica qué falta en orden claro cuando el formulario está incompleto', () => {
  expect(queFaltaNuevaTarea(base({ titulo: '   ' }))).toBe('Falta el nombre');
  expect(queFaltaNuevaTarea(base({ repo: '' }))).toBe('Falta elegir la carpeta');
  expect(queFaltaNuevaTarea(base({ estadoCarpeta: 'sin_git' }))).toBe('Falta preparar la carpeta con Git');
  expect(queFaltaNuevaTarea(base({ estadoCarpeta: 'no_existe' }))).toBe('La carpeta no existe');
  expect(queFaltaNuevaTarea(base({ criterio: '' }))).toBe('Falta describir qué debe hacer');
  expect(queFaltaNuevaTarea(base({ crearProyecto: false, proyectoId: '' }))).toBe('Falta elegir el proyecto');
  expect(queFaltaNuevaTarea(base({ deteccion: 'vacia' }))).toBe('Falta iniciar sesión en un agente');
  expect(queFaltaNuevaTarea(base({ faltaPlan: 'Falta autorizar la planificación', puedePlanificar: false }))).toBe(
    'Falta autorizar la planificación',
  );
  expect(queFaltaNuevaTarea(base())).toBe('');
});

test('avanza el paso y actualiza etiqueta y habilitación del botón principal', () => {
  const incompleto = base({ repo: '' });
  expect(pasoActualNuevaTarea(incompleto)).toBe(1);
  expect(etiquetaBotonPrincipal(incompleto)).toBe('Planificar');
  expect(principalDeshabilitadoNuevaTarea(incompleto)).toBe(true);

  const listoParaPlanificar = base();
  expect(pasoActualNuevaTarea(listoParaPlanificar)).toBe(2);
  expect(etiquetaBotonPrincipal(listoParaPlanificar)).toBe('Planificar');
  expect(principalDeshabilitadoNuevaTarea(listoParaPlanificar)).toBe(false);

  const planificando = base({ planificando: true, puedePlanificar: false });
  expect(etiquetaBotonPrincipal(planificando)).toBe('Planificando…');
  expect(principalDeshabilitadoNuevaTarea(planificando)).toBe(true);
  expect(queFaltaNuevaTarea(planificando)).toBe('');

  const planListoProyecto = base({ planListo: true, puedeCrear: true });
  expect(pasoActualNuevaTarea(planListoProyecto)).toBe(3);
  expect(etiquetaBotonPrincipal(planListoProyecto)).toBe('Crear proyecto');
  expect(principalDeshabilitadoNuevaTarea(planListoProyecto)).toBe(false);

  const planListoTarea = base({ crearProyecto: false, proyectoId: 'p1', criterio: '', planListo: true, puedeCrear: true });
  expect(pasoActualNuevaTarea(planListoTarea)).toBe(3);
  expect(etiquetaBotonPrincipal(planListoTarea)).toBe('Crear tarea');
  expect(principalDeshabilitadoNuevaTarea(planListoTarea)).toBe(false);
});
