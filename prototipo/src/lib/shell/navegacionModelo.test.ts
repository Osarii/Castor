import { expect, test } from 'bun:test';
import { abrirAcordeonDeVista, acordeonesIniciales, alternarFijado, cambiarAcordeon, CLAVE_NAVEGACION, gruposEspacio,
  esVistaAsistente, gruposNavegacion, grupoDe, opcionesGuardables, pestanaDeAjustes, seccionDeHoy, seccionFijada, inicialesCuenta, leerPreferencias, pestanaRecordada, ubicacionEspacio, vistaDestino } from './navegacionModelo';
import { cargarSeccion } from './cargadoresSecciones';

test('Coordinar es un destino propio que comparte la vista diferida de Conversar', () => {
  expect(vistaDestino('coordinar')).toBe('coordinar');
  expect(grupoDe('coordinar').id).toBe('bot-quimera');
  expect(seccionFijada('coordinar')).toMatchObject({ titulo: 'Coordinar', icono: 'nodo' });
  expect(esVistaAsistente('coordinar')).toBe(true);
  expect(esVistaAsistente('bot-quimera')).toBe(true);
  expect(esVistaAsistente('hoy')).toBe(false);
  const asistente = cargarSeccion('bot-quimera');
  expect(asistente).toBeDefined();
  expect(cargarSeccion('coordinar')).toBe(asistente);
});

test('la barra se deriva de ocho destinos y cada pestaña resuelve a su cabecera', () => {
  expect(gruposNavegacion.map(grupo => grupo.id)).toEqual([
    'hoy', 'proyectos', 'bot-quimera', 'conocimiento', 'reuniones', 'herramientas', 'automatizar', 'cuenta',
  ]);
  for (const grupo of gruposNavegacion) {
    for (const opcion of [...grupo.pestanas, ...grupo.mas]) {
      expect(vistaDestino(opcion.id)).toBe(opcion.id);
      expect(grupoDe(opcion.id).id).toBe(grupo.id);
    }
  }
});

test('los accesos anteriores resuelven a vistas concretas, incluida la acción Ver consumo', () => {
  expect(vistaDestino('tablero')).toBe('hoy');
  expect(vistaDestino('entradas')).toBe('reuniones');
  expect(vistaDestino('transcripciones')).toBe('reuniones');
  expect(vistaDestino('proyectos')).toBe('lista-proyectos');
  expect(vistaDestino('escucha')).toBe('reportes');
  expect(vistaDestino('quimera')).toBe('biblioteca');
  expect(vistaDestino('panel')).toBe('hoy');
  expect(grupoDe('consumo').id).toBe('cuenta');
  expect(grupoDe('biblioteca').id).toBe('conocimiento');
  expect(grupoDe('terminal').id).toBe('herramientas');
});

test('recuerda cada pestaña por sección y vuelve a la inicial cuando falta una elección', () => {
  const datos = { herramientas: 'notas', cuenta: 'consumo', reuniones: 'reportes', automatizar: 'trabajos', hoy: 'concentracion' } as const;
  expect(pestanaRecordada('herramientas', datos)).toBe('notas');
  expect(pestanaRecordada('cuenta', datos)).toBe('consumo');
  expect(pestanaRecordada('reuniones', datos)).toBe('reportes');
  expect(pestanaRecordada('automatizar', datos)).toBe('trabajos');
  expect(pestanaRecordada('hoy', datos)).toBe('concentracion');
  expect(pestanaRecordada('reuniones', {})).toBe('reuniones');
  expect(pestanaRecordada('bot-quimera', {})).toBe('bot-quimera');
});

test('los destinos ocultos resuelven sus fijados, enlaces y pestañas guardadas sin aparecer entre las opciones', () => {
  const destinos = { 'casos-verificados': 'biblioteca', directorio: 'cerebro', seguridad: 'cerebro', impacto: 'cerebro' } as const;
  const opciones = gruposNavegacion.flatMap(grupo => opcionesGuardables(grupo).map(opcion => opcion.id));
  for (const anterior of ['casos-verificados', 'directorio', 'seguridad', 'impacto'] as const) {
    const destino = destinos[anterior];
    expect(vistaDestino(anterior)).toBe(destino);
    expect(seccionFijada(anterior)?.id).toBe(destino);
    expect(ubicacionEspacio(anterior)?.hijo.id).toBe(destino);
    expect(opciones).not.toContain(anterior);
    const preferencias = leerPreferencias({ getItem: () => JSON.stringify({ pestanas: { conocimiento: anterior } }) });
    expect(pestanaRecordada('conocimiento', preferencias.pestanas)).toBe(destino);
  }
  expect(seccionFijada('proyecto-inexistente')).toBeUndefined();
});

test('Cupos, Presupuesto e Integración conservan su id y se recuerdan en su nuevo grupo', () => {
  expect(grupoDe('cupos').id).toBe('cuenta');
  expect(grupoDe('presupuesto').id).toBe('cuenta');
  expect(grupoDe('integracion').id).toBe('proyectos');
  expect(grupoDe('cupos').pestanas.map(p => p.id)).toEqual(expect.arrayContaining(['ajustes', 'cuotas', 'consumo', 'cupos', 'presupuesto', 'llaves', 'apariencia']));
  expect(grupoDe('cerebro').pestanas.map(p => p.id)).toEqual(['cerebro', 'preguntas', 'biblioteca']);
  expect(grupoDe('cerebro').mas).toEqual([]);
  for (const vista of ['cupos', 'presupuesto', 'integracion'] as const) {
    expect(seccionFijada(vista)?.id).toBe(vista);
    const preferencias = leerPreferencias({ getItem: () => JSON.stringify({ pestanas: { conocimiento: vista } }) });
    expect(preferencias.pestanas).toEqual({ [grupoDe(vista).id]: vista });
  }
  const guardadas = leerPreferencias({ getItem: () => '{"pestanas":{"cuenta":"consumo","conocimiento":"cupos"}}' });
  expect(guardadas.pestanas.cuenta).toBe('consumo');
});

test('Cupos selecciona Cuotas y los agentes de Ajustes tienen su propio destino', () => {
  expect(pestanaDeAjustes('cupos')).toBe('cuotas');
  expect(pestanaDeAjustes('llaves')).toBe('llaves');
  expect(pestanaDeAjustes('trabajos')).toBe('trabajos');
  expect(pestanaDeAjustes('ajustes-agentes')).toBe('ajustes-agentes');
  expect(pestanaDeAjustes('agentes')).toBeUndefined();
  expect(pestanaDeAjustes('consumo')).toBeUndefined();
});

test('recupera las preferencias locales y descarta opciones que ya no pertenecen al grupo', () => {
  const preferencias = leerPreferencias({ getItem: clave => {
    expect(clave).toBe(CLAVE_NAVEGACION);
    return JSON.stringify({ pestanas: { hoy: 'notas', herramientas: 'notas', proyectos: 'lista-proyectos' },
      fijados: ['a', 'b', 'a', '', null, 'c', 'd', 'e', 'f'] });
  } });
  expect(preferencias).toEqual({ pestanas: { herramientas: 'notas', proyectos: 'lista-proyectos' }, fijados: ['a', 'b', 'c', 'd', 'e'] });
  expect(leerPreferencias({ getItem: () => '{' })).toEqual({ pestanas: {}, fijados: [] });
  expect(leerPreferencias({ getItem() { throw new Error('Almacenamiento inaccesible'); } })).toEqual({ pestanas: {}, fijados: [] });
});

test('fija hasta cinco proyectos, conserva su orden y deja liberar un espacio', () => {
  const completos = ['a', 'b', 'c', 'd', 'e'];
  expect(alternarFijado(completos, 'f')).toBe(completos);
  expect(alternarFijado(alternarFijado(completos, 'b'), 'f')).toEqual(['a', 'c', 'd', 'e', 'f']);
  expect(alternarFijado([], ' ')).toEqual([]);
});

test('las iniciales salen del nombre de la cuenta', () => {
  expect(inicialesCuenta('  ángela  mora rojas ')).toBe('ÁM');
  expect(inicialesCuenta('Sol')).toBe('S');
  expect(inicialesCuenta(' ')).toBe('');
});

test('los acordeones abren y cierran por separado y conservan la elección guardada', () => {
  let abiertos = acordeonesIniciales(undefined, 'hoy');
  abiertos = cambiarAcordeon(abiertos, 'conocimiento', true);
  abiertos = cambiarAcordeon(abiertos, 'herramientas', true);
  expect(cambiarAcordeon(abiertos, 'conocimiento', true)).toBe(abiertos);
  abiertos = cambiarAcordeon(abiertos, 'conocimiento', false);
  const guardados = leerPreferencias({ getItem: () => JSON.stringify({ acordeones: [...abiertos, 'hoy', 'herramientas', null] }) });
  expect(acordeonesIniciales(guardados.acordeones, 'cerebro')).toEqual(['herramientas']);
  const todosCerrados = leerPreferencias({ getItem: () => '{"acordeones":[]}' });
  expect(acordeonesIniciales(todosCerrados.acordeones, 'terminal')).toEqual([]);
  expect(acordeonesIniciales(undefined, 'terminal')).toEqual(['herramientas']);
});

test('cada destino de Espacio activa su hijo y abre su grupo sin cerrar los demás', () => {
  expect(gruposEspacio.map(grupo => grupo.id)).toEqual(['conocimiento', 'reuniones', 'herramientas', 'automatizar']);
  for (const grupo of gruposEspacio) {
    for (const hijo of [...grupo.pestanas, ...grupo.mas]) {
      expect(ubicacionEspacio(hijo.id)).toEqual({ grupo: grupo.id, hijo });
      expect(abrirAcordeonDeVista([], hijo.id)).toEqual([grupo.id]);
    }
  }
  expect(ubicacionEspacio('transcripciones')?.hijo.id).toBe('reuniones');
  const abiertos = abrirAcordeonDeVista(['reuniones'], 'casos-verificados');
  expect(abiertos).toEqual(['reuniones', 'conocimiento']);
  expect(ubicacionEspacio('proyectos')).toBeUndefined();
  expect(abrirAcordeonDeVista(abiertos, 'proyectos')).toBe(abiertos);
  expect(abrirAcordeonDeVista(undefined, 'hoy')).toBeUndefined();
  expect(abrirAcordeonDeVista(undefined, 'notas', 'cerebro')).toEqual(['conocimiento', 'herramientas']);
});

test('Hoy agrupa los accesos anteriores y Proyectos ofrece Fases como tercera pestaña', () => {
  expect(grupoDe('hoy').pestanas).toEqual([]);
  expect(seccionDeHoy('en-curso')).toBe('en-curso');
  expect(seccionDeHoy('terminadas-hoy')).toBe('terminadas-hoy');
  expect(seccionDeHoy('hoy')).toBeUndefined();
  expect(seccionDeHoy('actividad')).toBeUndefined();
  expect(grupoDe('en-curso').id).toBe('hoy');
  expect(grupoDe('terminadas-hoy').id).toBe('hoy');
  expect(grupoDe('actividad').id).toBe('hoy');
  expect(grupoDe('fases-proyecto').pestanas.map(p => p.id)).toEqual(['lista-proyectos', 'lienzo', 'fases-proyecto', 'integracion']);
  expect(opcionesGuardables(grupoDe('hoy')).map(p => p.id)).toEqual(['hoy', 'en-curso', 'terminadas-hoy', 'actividad', 'concentracion']);
});

test('reanuda los cinco destinos guardados y migra Fases por proyecto desde Hoy', () => {
  for (const ultimaVista of ['hoy', 'en-curso', 'terminadas-hoy', 'fases-proyecto', 'actividad'] as const) {
    expect(leerPreferencias({ getItem: () => JSON.stringify({ ultimaVista }) }).ultimaVista).toBe(ultimaVista);
  }
  const migradas = leerPreferencias({ getItem: () => '{"pestanas":{"hoy":"fases-proyecto"}}' });
  expect(migradas.ultimaVista).toBe('fases-proyecto');
  expect(pestanaRecordada('proyectos', migradas.pestanas)).toBe('fases-proyecto');
});
