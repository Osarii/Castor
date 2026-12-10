import { expect, test } from 'bun:test';
import type { Accion, Contexto } from '../modelo';
import {
  accionErrorHilo,
  calcularEstadoScroll,
  construirPartesMensaje,
  debeMostrarBajar,
  describirHerramienta,
  estadoHerramientaEnIndice,
  etiquetaPildoraBajar,
  requiereAprobacion,
  segmentarPartes,
  textoBajarAlFinal,
  type EstadoEjecucionPropuesta,
  type ParteMensaje,
} from './partesModelo';

const contexto: Contexto = {
  proyectos: ['Quimera', 'Castor'],
  tareas: [{ nombre: 'Portar hilo', estado: 'trabajando' }],
  ventanas: [],
};

const base: EstadoEjecucionPropuesta = {
  aplicando: false,
  aplicada: false,
  interrumpida: false,
  descartada: false,
  pasosCompletados: 0,
};

test('calcula el estado de cada herramienta a lo largo del ciclo de vida', () => {
  expect(estadoHerramientaEnIndice(0, base)).toBe('por_aprobar');
  expect(estadoHerramientaEnIndice(1, base)).toBe('por_aprobar');

  const enCurso: EstadoEjecucionPropuesta = { ...base, aplicando: true, pasosCompletados: 1 };
  expect(estadoHerramientaEnIndice(0, enCurso)).toBe('hecho');
  expect(estadoHerramientaEnIndice(1, enCurso)).toBe('en_curso');
  expect(estadoHerramientaEnIndice(2, enCurso)).toBe('por_aprobar');

  const hecha: EstadoEjecucionPropuesta = { ...base, aplicada: true, pasosCompletados: 2 };
  expect(estadoHerramientaEnIndice(0, hecha)).toBe('hecho');
  expect(estadoHerramientaEnIndice(1, hecha)).toBe('hecho');

  const interrumpida: EstadoEjecucionPropuesta = { ...base, interrumpida: true, pasosCompletados: 1 };
  expect(estadoHerramientaEnIndice(0, interrumpida)).toBe('hecho');
  expect(estadoHerramientaEnIndice(1, interrumpida)).toBe('cancelado');

  const descartada: EstadoEjecucionPropuesta = { ...base, descartada: true };
  expect(estadoHerramientaEnIndice(0, descartada)).toBe('cancelado');
});

test('describe acciones reales con verbo, destino en mono e ícono correspondiente', () => {
  const acciones: Accion[] = [
    { tipo: 'proyecto', proyecto: 0 },
    { tipo: 'tarea', tarea: 0 },
    { tipo: 'buscar', texto: 'orbe' },
    { tipo: 'tema', tema: 'claro' },
    { tipo: 'borrador', proyecto: 1, titulo: 'Revisar diseño', criterio: 'Sin sombras' },
    { tipo: 'resumir' },
  ];
  const partes = acciones.map((a, i) => describirHerramienta(a, contexto, i, base));
  expect(partes.map(p => [p.verbo, p.destino, p.icono])).toEqual([
    ['Abrir proyecto', 'Quimera', 'maletin'],
    ['Abrir tarea', 'Portar hilo', 'hecho'],
    ['Buscar', 'orbe', 'buscar'],
    ['Cambiar tema', 'claro', 'sol'],
    ['Preparar tarea', 'Revisar diseño', 'notas'],
    ['Resumir', '2 proyectos · 1 tareas', 'onda'],
  ]);
  expect(partes[4].campos).toEqual([
    { etiqueta: 'Proyecto', valor: 'Castor' },
    { etiqueta: 'Título', valor: 'Revisar diseño' },
    { etiqueta: 'Criterio', valor: 'Sin sombras' },
  ]);
});

test('construye partes con herramientas antes del texto y agrupa herramientas consecutivas', () => {
  const acciones: Accion[] = [
    { tipo: 'proyecto', proyecto: 0 },
    { tipo: 'buscar', texto: 'hilo' },
  ];
  const partes = construirPartesMensaje('Listo para revisar.', acciones, contexto, base);
  expect(partes.map(p => p.tipo)).toEqual(['herramienta', 'herramienta', 'texto']);

  const segmentos = segmentarPartes(partes);
  expect(segmentos).toHaveLength(2);
  expect(segmentos[0].tipo).toBe('herramientas');
  if (segmentos[0].tipo === 'herramientas') {
    expect(segmentos[0].partes).toHaveLength(2);
  }
  expect(segmentos[1].tipo).toBe('parte');
});

test('el segmentador soporta partes futuras de razonamiento, fuentes y archivos', () => {
  const partes: ParteMensaje[] = [
    { tipo: 'razonamiento', texto: 'Analizando' },
    { tipo: 'texto', texto: 'Respuesta' },
    { tipo: 'fuente', id: 's1', titulo: 'Manual', url: 'https://example.org' },
    { tipo: 'fuente', id: 's2', titulo: 'Guía' },
    { tipo: 'archivo', nombre: 'nota.md', tipoMime: 'text/markdown' },
  ];
  const segmentos = segmentarPartes(partes);
  expect(segmentos.map(s => s.tipo)).toEqual(['parte', 'parte', 'fuentes', 'parte']);
  if (segmentos[2].tipo === 'fuentes') {
    expect(segmentos[2].partes).toHaveLength(2);
  }
});

test('requiereAprobacion solo es verdadero antes de aplicar, interrumpir o descartar', () => {
  const acciones: Accion[] = [{ tipo: 'resumir' }];
  expect(requiereAprobacion([], base)).toBe(false);
  expect(requiereAprobacion(acciones, base)).toBe(true);
  expect(requiereAprobacion(acciones, { ...base, aplicando: true })).toBe(false);
  expect(requiereAprobacion(acciones, { ...base, aplicada: true })).toBe(false);
  expect(requiereAprobacion(acciones, { ...base, interrumpida: true })).toBe(false);
  expect(requiereAprobacion(acciones, { ...base, descartada: true })).toBe(false);
});

test('clasifica el error del hilo entre comprobar sesión y reintentar', () => {
  expect(accionErrorHilo('', true, true)).toBe('ninguna');
  expect(accionErrorHilo('Falló la red', false, true)).toBe('sesion');
  expect(accionErrorHilo('La sesión expiró', true, true)).toBe('sesion');
  expect(accionErrorHilo('Tiempo agotado', true, true)).toBe('reintentar');
  expect(accionErrorHilo('Tiempo agotado', true, false)).toBe('ninguna');
});

test('calcula visibilidad y etiquetas de la píldora Ir al final', () => {
  const enFondo = calcularEstadoScroll(500, 400, 920);
  expect(enFondo).toEqual({ enFondo: true, lejos: false });
  expect(debeMostrarBajar(enFondo, 0)).toBe(false);
  expect(debeMostrarBajar(enFondo, 3)).toBe(false);

  const subidoPoco = calcularEstadoScroll(350, 400, 920);
  expect(subidoPoco).toEqual({ enFondo: false, lejos: false });
  expect(debeMostrarBajar(subidoPoco, 0)).toBe(false);
  expect(debeMostrarBajar(subidoPoco, 2)).toBe(true);

  const subidoLejos = calcularEstadoScroll(50, 400, 920);
  expect(subidoLejos).toEqual({ enFondo: false, lejos: true });
  expect(debeMostrarBajar(subidoLejos, 0)).toBe(true);

  expect(textoBajarAlFinal(0)).toBe('Ir al final');
  expect(textoBajarAlFinal(1)).toBe('1 mensaje nuevo · Ir al final');
  expect(textoBajarAlFinal(4)).toBe('4 mensajes nuevos · Ir al final');
  expect(etiquetaPildoraBajar(0)).toBe('Ir al final');
  expect(etiquetaPildoraBajar(1)).toBe('1 nuevo');
  expect(etiquetaPildoraBajar(120)).toBe('99+ nuevos');
});
