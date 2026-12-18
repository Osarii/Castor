import { expect, test } from 'bun:test';
import { compile } from 'svelte/compiler';
import { render } from 'svelte/server';
import type { EstadoTarea, TareaObjetivo } from '../persistente/contrato';
import type { LecturaFaseTablero } from '$lib/servicios/planVivo';
import { nombreProveedor } from '../persistente/resumenFases';
import { columnaFase, pasosTablero, separarRelevo, type ColumnaTablero } from './tableroModelo';
import {
  claveTableroProyecto, crearTarjetaManual, leerPreferenciasTablero, moverTarjetaManual, propuestaFase, resolverPropuesta,
} from './tarjetasManualesModelo';

test('cada estado de fase tiene un destino y solo la auditoría activa va a revisión', () => {
  const columnas = {
    pendiente: 'pendiente', esperando_aprobacion: 'fallida', en_curso: 'en_curso',
    verificada: 'verificada', fallida: 'fallida', fallida_auditoria: 'fallida',
    auditoria_incompleta: 'fallida', descartada: null, bloqueada: 'fallida', parcial: 'fallida',
  } satisfies Record<EstadoTarea, ColumnaTablero | null>;
  for (const [estado, columna] of Object.entries(columnas)) {
    expect(columnaFase(estado as EstadoTarea)).toBe(columna);
    expect(columnaFase(estado as EstadoTarea, true)).toBe(
      estado === 'en_curso' || estado === 'auditoria_incompleta' ? 'revisando' : columna,
    );
  }
  expect(columnaFase('pendiente', false, true)).toBe('fallida');
  expect(columnaFase('verificada', false, true)).toBe('fallida');
});

test('usa los pasos previstos hasta que el motor informa el avance', () => {
  const fase = { estado: 'pendiente', plan_fase: { pasos: ['Preparar', 'Probar'] } } as TareaObjetivo;
  expect(pasosTablero(fase).map(paso => paso.estado)).toEqual(['pendiente', 'pendiente']);
  expect(pasosTablero({ ...fase, estado: 'verificada' }).map(paso => paso.estado)).toEqual(['hecho', 'hecho']);
  const pasos = [
    { texto: 'Preparar', indice: 0, estado: 'hecho' },
    { texto: 'Probar', indice: 1, estado: 'en_curso' },
  ] as const;
  const lectura = { avance: { avance: { paso_actual: 1, pasos: [...pasos] } } } as LecturaFaseTablero;
  expect(pasosTablero({ ...fase, estado: 'en_curso' }, lectura)).toEqual([...pasos]);
});

test('Svelte muestra el relevo como texto plano junto al agente y la hora', async () => {
  const src = await Bun.file(new URL('./NotasRelevoTablero.svelte', import.meta.url)).text();
  const { code } = compile(src, { generate: 'server' }).js;
  const svelteServer = require('svelte/internal/server');
  const cargar = new Function('$', 'nombreProveedor', code.replace(/^import .*\n/gm, '').replace('export default', 'return'));
  const Componente = cargar(svelteServer, nombreProveedor);
  const texto = '<img src=x onerror=alert(1)>\n**sin Markdown** & contenido';
  const { body } = render(Componente, { props: { notas: [{ texto, hora_ms: 0, agente: 'codex' }] } });
  expect(body).toContain('&lt;img src=x onerror=alert(1)>\n**sin Markdown** &amp; contenido');
  expect(body).not.toContain('<img');
  expect(body).toContain('Codex');
  expect(body).toContain('datetime="1970-01-01T00:00:00.000Z"');
  const conTitulos = render(Componente, { props: { notas: [{ texto: '## Hecho\n- Fuentes listas', hora_ms: 0, agente: 'codex' }] } }).body;
  expect(conTitulos).not.toContain('##');
  expect(conTitulos).toContain('>Hecho</strong>');
  expect(conTitulos).toContain('- Fuentes listas');
});

test('recupera las tarjetas antiguas, incluso las de texto vacío, y conserva el formato original', () => {
  const kanban = [
    { id: 'a', texto: 'Primera', columna: 'En curso', color: 'verde' },
    { id: 'a', texto: '', columna: 'Hecho' },
    { otro: 'formato desconocido' },
  ];
  const original = structuredClone(kanban);
  const preferencias = leerPreferenciasTablero({ kanban });
  expect(preferencias.manuales.map(({ texto, columnaAnterior }) => [texto, columnaAnterior]))
    .toEqual([['Primera', 'En curso'], ['', 'Hecho']]);
  expect(new Set(preferencias.manuales.map(t => t.id)).size).toBe(2);
  const guardado = JSON.parse(JSON.stringify({ kanban, ...preferencias, manuales: [] }));
  expect(guardado.kanban).toEqual(original);
  expect(leerPreferenciasTablero(guardado).manuales).toEqual([]);
});

test('aceptar o descartar una propuesta se guarda una sola vez', () => {
  const relevo = separarRelevo({
    texto: '## Hallazgos\n- Un archivo importante\n\n## Propuestas\n- Añadir búsqueda\n- Añadir búsqueda\n- Arreglar el pie\n## Qué falta\nPruebas',
    hora_ms: 100, agente: 'codex',
  });
  expect(relevo.nota.texto).toContain('## Qué falta\nPruebas');
  expect(relevo.nota.texto).not.toContain('Añadir búsqueda');
  expect(relevo.propuestas).toEqual(['Añadir búsqueda', 'Arreglar el pie']);
  const [aceptada, descartada] = relevo.propuestas.map(texto => propuestaFase('objetivo', 'fase', texto));
  const aceptacion = resolverPropuesta(leerPreferenciasTablero({}), aceptada, 'manual-1');
  const guardadas = resolverPropuesta(aceptacion, descartada);
  expect(guardadas.manuales).toEqual([crearTarjetaManual('manual-1', 'Añadir búsqueda')]);
  expect(guardadas.propuestasResueltas).toEqual([aceptada.id, descartada.id]);
  expect(resolverPropuesta(guardadas, aceptada, 'duplicada')).toBe(guardadas);
  expect(resolverPropuesta(guardadas, descartada, 'duplicada')).toBe(guardadas);
});

test('el orden manual se conserva y un movimiento inválido deja intactas las tarjetas', () => {
  const tarjetas = ['a', 'b', 'c'].map(id => crearTarjetaManual(id, id));
  expect(moverTarjetaManual(tarjetas, 'fase-del-motor', 1)).toBe(tarjetas);
  expect(moverTarjetaManual(tarjetas, 'a', -1)).toBe(tarjetas);
  const ordenadas = moverTarjetaManual(tarjetas, 'a', 2);
  expect(tarjetas.map(t => t.id)).toEqual(['a', 'b', 'c']);
  expect(leerPreferenciasTablero(JSON.parse(JSON.stringify({ manuales: ordenadas }))).manuales.map(t => t.id)).toEqual(['b', 'c', 'a']);
  expect(moverTarjetaManual(ordenadas, 'a', 1).map(t => t.id)).toEqual(['b', 'a', 'c']);
});

test('Lista es la vista inicial y la opción guardada se lee por proyecto', () => {
  const datos = new Map([
    [claveTableroProyecto('uno'), JSON.stringify({ vistaTablero: 'tablero' })],
    [claveTableroProyecto('dos'), JSON.stringify({ vistaTablero: 'inválida' })],
  ]);
  const vista = (id: string) => leerPreferenciasTablero(JSON.parse(datos.get(claveTableroProyecto(id)) ?? '{}')).vistaTablero;
  expect(vista('uno')).toBe('tablero');
  expect(vista('dos')).toBe('lista');
  expect(vista('nuevo')).toBe('lista');
});
