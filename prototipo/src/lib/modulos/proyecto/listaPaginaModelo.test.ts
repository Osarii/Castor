import { expect, test } from 'bun:test';
import type { TareaTablero } from '../tablero/tableroModelo';
import { fasesDeLaTira, contarTareasPendientes, estadoProyecto, ordenarProyectos, segmentosProyecto } from './listaPaginaModelo';

test('cuenta las tareas que necesitan atención y las que tienen error', () => {
  expect(contarTareasPendientes([])).toBe(0);
  expect(contarTareasPendientes([{ estado: 'necesita' }, { estado: 'error' }, { estado: 'lista' }])).toBe(2);
});

test('ordena proyectos por urgencia y mantiene el orden previo dentro del mismo grupo', () => {
  const proyectos = [
    { nombre: 'Vacío', tareas: [], integrado: false },
    { nombre: 'Terminado', tareas: [{ estado: 'hecha' }], integrado: true },
    { nombre: 'En curso', tareas: [{ estado: 'trabajando' }], integrado: false },
    { nombre: 'Error', tareas: [{ estado: 'error' }], integrado: true },
    { nombre: 'Aprobación', tareas: [{ estado: 'necesita' }], integrado: false },
  ];
  expect(ordenarProyectos(proyectos, p => estadoProyecto(p.tareas, p.integrado)).map(p => p.nombre))
    .toEqual(['Error', 'Aprobación', 'En curso', 'Terminado', 'Vacío']);
  expect(estadoProyecto(proyectos[3].tareas, true).texto).toBe('Te necesita');
  expect(estadoProyecto([], false).texto).toBe('Sin tareas');
});

test('cada fase conserva su identidad al verificarse y se distingue de las activas y bloqueadas', () => {
  const fases = [
    { id: 'primera', estado: 'en_curso' },
    { id: 'segunda', estado: 'bloqueada' },
    { id: 'tercera', estado: 'pendiente' },
  ] as const;
  const tarea = { id: 't', titulo: 'Entrega', objetivo: { tareas: fases } };
  const antes = segmentosProyecto([tarea]);
  expect(antes.map(f => f.tono)).toEqual(['activa', 'atencion', 'pendiente']);
  const despues = segmentosProyecto([{ ...tarea, objetivo: { tareas: [{ ...fases[0], estado: 'verificada' }, ...fases.slice(1)] } }]);
  expect(despues.map(f => f.id)).toEqual(antes.map(f => f.id));
  expect(despues.map(f => f.tono)).toEqual(['verificada', 'atencion', 'pendiente']);
  expect(segmentosProyecto([])).toEqual([]);
});

test('la tira abre fase-1 de la ronda que manda y la numera dentro de su plan', () => {
  const proyecto = { id: 'p', nombre: 'Glosa' };
  const ronda = (id: string, cantidad: number): TareaTablero => ({
    id, proyecto, titulo: 'Glosa, otra ronda',
    objetivo: { tareas: Array.from({ length: cantidad }, (_, i) => ({
      id: 'fase-' + (i + 1), estado: id === 'activa' ? 'en_curso' : 'verificada',
      criterio: 'Ajustar frases', intentos: 0, intentos_agente: 0, intentos_totales: 0,
      depende_de: [], revision_manual: false, archivos_aceptacion: [], agentes: [], motivo: '',
    })) },
  });
  const original = ronda('original', 6), activa = ronda('activa', 1);
  const tira = fasesDeLaTira([original, activa]);
  expect(tira).toHaveLength(1);
  expect(tira[0]).toMatchObject({ numero: 1, titulo: 'Ajustar frases', tarea: 'activa', fase: 'fase-1' });
  expect(tira[0].id).not.toBe(fasesDeLaTira([original])[0].id);
  expect(fasesDeLaTira([])).toEqual([]);
});
