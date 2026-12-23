import { expect, test } from 'bun:test';
import { get } from 'svelte/store';
import type { invoke } from '@tauri-apps/api/core';
import type { listen } from '@tauri-apps/api/event';
import { bloquesMarkdown, tramosMarkdown } from './markdown';
import { editarEntrada, fechaLocal, nuevaEntrada, textoDisparador, textoProxima, validar, type Automatizacion, type Cambio, type Corrida } from './modelo';
import { crearCliente } from './servicio';
import { crearStore } from './store';
import { crearEntrega } from './salidas';

function entrada() {
  const e = nuevaEntrada('facturas', 'oficina', true);
  e.pasos[0].carpeta = '/Facturas';
  return e;
}

const a: Automatizacion = { ...entrada(), id: 'a', creada: 10, proxima: null, salida: { aviso: true, chat_proyecto: true } };
const c: Corrida = {
  id: 'c', automatizacion_id: a.id, proyecto_id: a.proyecto_id, inicio: 1000, fin: null,
  estado: 'corriendo', motivo: 'manual', resumen: null, error: null,
};
const lista: Corrida = { ...c, estado: 'lista', fin: 3000, resumen: '# Resumen\n1\n2\n3\n4' };

function doble(resolver: (comando: string) => unknown = () => undefined) {
  const llamadas: [string, unknown][] = [];
  let listener: ((e: { payload: Cambio }) => void) | undefined;
  let suscripciones = 0;
  const invocar = (async (comando, args) => {
    llamadas.push([comando, args]);
    return resolver(comando);
  }) as typeof invoke;
  const escuchar = (async (canal, f, opciones) => {
    suscripciones++;
    expect(canal).toBe('automatizaciones:cambio');
    expect(opciones).toEqual({ target: 'main' });
    listener = f as typeof listener;
    return () => { listener = undefined; };
  }) as typeof listen;
  return {
    cliente: crearCliente(invocar, escuchar), llamadas,
    emitir: (corrida: Corrida) => listener?.({ payload: { automatizacion_id: a.id, corrida } }),
    suscripciones: () => suscripciones,
  };
}

test('la plantilla queda lista al elegir la carpeta y respeta la cuenta elegida', () => {
  const e = nuevaEntrada('facturas', 'oficina', true);
  expect(e).toMatchObject({ id: null, nombre: 'Resumen semanal de facturas', disparador: { tipo: 'semanal', dias: [1], hora: '08:00' } });
  expect(e.pasos[0]).toMatchObject({ tipo: 'agente', agente: 'codex', cuenta: 'oficina', carpeta: '' });
  expect(validar(e)).toContain('carpeta');
  e.pasos[0].carpeta = '/Facturas';
  expect(validar(e)).toBeNull();
});

test('aplica los límites de caracteres y de pasos, incluso con caracteres suplementarios', () => {
  const e = entrada();
  expect(validar({ ...e, nombre: '  ' })).toContain('nombre');
  expect(validar({ ...e, nombre: '📁'.repeat(120) })).toBeNull();
  expect(validar({ ...e, nombre: 'a'.repeat(121) })).toContain('nombre');
  expect(validar({ ...e, pasos: [] })).toContain('20');
  expect(validar({ ...e, pasos: Array.from({ length: 21 }, (_, i) => ({ ...e.pasos[0], id: `p_${i}` })) })).toContain('20');
  expect(validar({ ...e, pasos: Array.from({ length: 20 }, (_, i) => ({ ...e.pasos[0], id: `paso_${i}`, instruccion: 'a'.repeat(8000) })) })).toBeNull();
  expect(validar({ ...e, pasos: [{ ...e.pasos[0], instruccion: ' '.repeat(10) }] })).toContain('instrucción');
  expect(validar({ ...e, pasos: [{ ...e.pasos[0], instruccion: 'a'.repeat(8001) }] })).toContain('instrucción');
  expect(validar({ ...e, pasos: [{ ...e.pasos[0], carpeta: 'Facturas' }] })).toContain('absoluta');
});

test('rechaza horas inválidas y días ausentes, repetidos o fuera de rango', () => {
  const e = entrada();
  for (const hora of ['8:00', '24:00', '09:60', '09:50Z']) {
    expect(validar({ ...e, disparador: { tipo: 'diario', hora } })).toContain('hora');
  }
  for (const dias of [[], [1, 1], [0], [8], [1.5]]) {
    expect(validar({ ...e, disparador: { tipo: 'semanal', hora: '23:59', dias } })).toContain('días');
  }
  expect(validar({ ...e, disparador: { tipo: 'semanal', hora: '00:00', dias: [1, 2, 3, 4, 5, 6, 7] } })).toBeNull();
});

test('presenta los horarios en español y la próxima ejecución en la zona local', () => {
  expect(textoDisparador({ tipo: 'manual' })).toBe('Solo manual');
  expect(textoDisparador({ tipo: 'diario', hora: '07:30' })).toBe('Cada día a las 07:30');
  expect(textoDisparador({ tipo: 'semanal', hora: '08:00', dias: [1] })).toBe('Cada lunes a las 08:00');
  expect(textoDisparador({ tipo: 'semanal', hora: '08:00', dias: [7, 1] })).toBe('Cada lunes y domingo a las 08:00');
  const proxima = new Date(2025, 11, 15, 8).getTime();
  expect(fechaLocal(proxima)).toMatch(/lunes.*15.*dic.*08:00/);
  expect(textoProxima({ ...a, proxima })).toBe(`Próxima: ${fechaLocal(proxima)}`);
  expect(textoProxima({ ...a, proxima, pausada: true })).toBe('Pausada');
});

test('edita mediante una copia de los pasos y la programación guardada', () => {
  const e = editarEntrada(a);
  e.pasos[0].carpeta = '/Otra';
  e.salida.aviso = false;
  if (e.disparador.tipo === 'semanal') e.disparador.dias.push(2);
  expect(a.pasos[0].carpeta).toBe('/Facturas');
  expect(a.salida.aviso).toBe(true);
  expect(a.disparador).toEqual({ tipo: 'semanal', dias: [1], hora: '08:00' });
});

test('invoca los siete comandos con camelCase para argumentos y snake_case dentro del contrato', async () => {
  const { cliente, llamadas } = doble();
  const e = { ...entrada(), nombre: ' Resumen ' };
  await cliente.listar();
  await cliente.listar('facturas');
  await cliente.guardar(e);
  await cliente.borrar('a');
  await cliente.pausar('a', true);
  await cliente.ejecutar('a');
  await cliente.corridas('a');
  await cliente.cancelar('c');
  await expect(cliente.guardar({ ...e, pasos: [] })).rejects.toThrow('pasos');
  expect(llamadas).toEqual([
    ['automatizaciones_listar', { proyectoId: null }],
    ['automatizaciones_listar', { proyectoId: 'facturas' }],
    ['automatizaciones_guardar', { automatizacion: { ...e, nombre: 'Resumen' } }],
    ['automatizaciones_borrar', { id: 'a' }],
    ['automatizaciones_pausar', { id: 'a', pausada: true }],
    ['automatizaciones_ejecutar', { id: 'a' }],
    ['automatizaciones_corridas', { id: 'a' }],
    ['automatizaciones_cancelar', { corridaId: 'c' }],
  ]);
});

test('escucha una sola vez y entrega el resultado aunque nunca se haya abierto la pantalla', async () => {
  const d = doble(cmd => cmd === 'automatizaciones_listar' ? [a] : []);
  const entregas: Corrida[] = [];
  const store = crearStore(d.cliente, async (_, corrida) => { entregas.push(corrida); });
  await Promise.all([store.iniciar(), store.iniciar()]);
  d.emitir(c);
  d.emitir(lista);
  d.emitir(lista);
  d.emitir({ ...lista, id: 'otra', estado: 'cancelada' });
  await Bun.sleep(0);
  expect(d.suscripciones()).toBe(1);
  expect(entregas).toEqual([lista]);
  expect(get(store).corridas.a.find(r => r.id === c.id)).toEqual(lista);
});

test('una respuesta en curso tardía de Ejecutar o Corridas conserva el estado terminal', async () => {
  const d = doble(cmd => cmd === 'automatizaciones_listar' ? [a] : cmd === 'automatizaciones_corridas' ? [c] : c);
  const store = crearStore(d.cliente, async () => {});
  await store.iniciar();
  const ejecutar = store.ejecutar(a.id);
  d.emitir(lista);
  await ejecutar;
  await store.cargarCorridas(a.id);
  expect(get(store).corridas.a).toEqual([lista]);
});

test('el historial conserva las 50 corridas más recientes y se limpia al borrar', async () => {
  const d = doble(cmd => cmd === 'automatizaciones_listar' ? [a] : Array.from({ length: 54 }, (_, i) => ({ ...lista, id: String(i), inicio: i })));
  const store = crearStore(d.cliente, async () => {});
  await store.cargar();
  await store.cargarCorridas(a.id);
  const historial = get(store).corridas.a;
  expect(historial.length).toBe(50);
  expect(historial[0].inicio).toBe(53);
  expect(historial.at(-1)?.inicio).toBe(4);
  await store.borrar(a.id);
  expect(get(store).lista).toEqual([]);
  expect(get(store).corridas).toEqual({});
});

test('respeta Avisarme y escribe las primeras cuatro líneas del resumen en el proyecto correcto', async () => {
  let activos = false;
  const avisos: string[] = [];
  const mensajes: unknown[] = [];
  const entregar = crearEntrega({
    avisosActivos: () => activos,
    async enviarAvisosSistema(entradas) { avisos.push(...entradas.map(v => v.cuerpo)); },
    agregarMensajeChat: (proyecto, mensaje) => mensajes.push({ ...mensaje, proyecto }),
  });
  await entregar(a, lista);
  expect(avisos).toEqual([]);
  expect(mensajes).toEqual([{
    id: 'automatizacion:c', proyecto: 'facturas', rol: 'sistema',
    texto: 'Resumen semanal de facturas\n\nLista\n\n# Resumen\n1\n2\n3',
  }]);
  activos = true;
  await entregar({ ...a, salida: { aviso: true, chat_proyecto: false } }, { ...lista, estado: 'error', resumen: null, error: 'Sin sesión' });
  expect(avisos).toEqual(['Error. Sin sesión']);
  expect(mensajes).toHaveLength(1);
});

test('interpreta las tablas e instrucciones del resumen y conserva HTML y URL inseguras como texto', () => {
  expect(bloquesMarkdown('# Facturas\n\n| Proveedor | Total |\n| --- | ---: |\n| A | 200 |\n\n- Vencida')).toEqual([
    { tipo: 'titulo', nivel: 1, texto: 'Facturas' },
    { tipo: 'tabla', encabezados: ['Proveedor', 'Total'], filas: [['A', '200']] },
    { tipo: 'lista', ordenada: false, inicio: 1, items: ['Vencida'] },
  ]);
  expect(tramosMarkdown('**Aviso** <script> [abrir](javascript:foo) [Factura](https://example.test/a)')).toEqual([
    { tipo: 'negrita', texto: 'Aviso' },
    { tipo: 'texto', texto: ' <script> [abrir](javascript:foo) ' },
    { tipo: 'enlace', texto: 'Factura', url: 'https://example.test/a' },
  ]);
});

test('guardar, pausar y reanudar actualizan la lista con el próximo horario devuelto por el motor', async () => {
  let actual = a;
  const d = doble(() => actual);
  const store = crearStore(d.cliente, async () => {});
  await store.guardar(entrada());
  expect(get(store).lista).toEqual([a]);
  actual = { ...a, pausada: true };
  await store.pausar(a.id, true);
  expect(get(store).lista[0].pausada).toBe(true);
  actual = { ...a, pausada: false, proxima: 4500 };
  await store.pausar(a.id, false);
  expect(get(store).lista).toEqual([actual]);
});

test('comunica un fallo de suscripción y permite conectarse de nuevo', async () => {
  const { cliente } = doble();
  let intentos = 0;
  const store = crearStore({
    ...cliente,
    async escuchar() {
      if (++intentos === 1) throw new Error('Escucha no disponible');
      return () => {};
    },
  }, async () => {});
  await expect(store.iniciar()).rejects.toThrow('Escucha no disponible');
  expect(get(store).errorEscucha).toContain('Escucha no disponible');
  await store.iniciar();
  expect(get(store).errorEscucha).toBe('');
  await store.iniciar();
  expect(intentos).toBe(2);
});

test('valida intervalos, carpetas y fases, y presenta su frecuencia', () => {
  const e = entrada();
  for (const minutos of [0, 4, 5.5, NaN, 525601]) expect(validar({ ...e, disparador: { tipo: 'intervalo', minutos } })).toContain('intervalo');
  for (const minutos of [5, 60, 120]) expect(validar({ ...e, disparador: { tipo: 'intervalo', minutos } })).toBeNull();
  expect(textoDisparador({ tipo: 'intervalo', minutos: 120 })).toBe('Cada 2 horas');
  expect(textoDisparador({ tipo: 'intervalo', minutos: 5 })).toBe('Cada 5 minutos');
  expect(validar({ ...e, disparador: { tipo: 'carpeta', carpeta: 'relativa', extension: null, subcarpetas: false } })).toContain('absoluta');
  expect(validar({ ...e, disparador: { tipo: 'carpeta', carpeta: '/Entrada', extension: '.pdf', subcarpetas: true } })).toContain('sin punto');
  expect(validar({ ...e, disparador: { tipo: 'fase', proyecto_id: '' } })).toContain('proyecto');
});

test('cada paso nuevo tiene identidad y valida las referencias al reordenar', () => {
  const e = entrada(); const segundo = entrada().pasos[0];
  expect(segundo.id).not.toBe(e.pasos[0].id);
  segundo.instruccion = `Usá {{pasos.${e.pasos[0].id}.salida.campo.otro}} y {{disparador.archivos}} {{fecha}}`;
  e.pasos.push(segundo); expect(validar(e)).toBeNull();
  e.pasos.reverse(); expect(validar(e)).toContain('anterior');
  e.pasos = [{ ...segundo, instruccion: '{{eval(1)}}' }]; expect(validar(e)).toContain('no es válida');
  e.pasos[0].instruccion = '{{fecha'; expect(validar(e)).toContain('cerrar');
  e.pasos = [segundo, { ...segundo }]; expect(validar(e)).not.toBeNull();
});

test('asigna identificadores estables al editar datos anteriores', () => {
  const anterior = { ...a, pasos: a.pasos.map(({ id, nombre, ...p }) => p) };
  const editada = editarEntrada(anterior); expect(editada.pasos[0].id).toBe('paso_1');
  expect(editarEntrada({ ...a, pasos: editada.pasos }).pasos[0].id).toBe('paso_1');
});

test('la prueba aislada usa el comando nuevo con argumentos del contrato', async () => {
  const { cliente, llamadas } = doble(() => ({ ...c, prueba: true })); const e = entrada();
  await cliente.probarPaso(e, e.pasos[0].id!, 'ejemplo');
  expect(llamadas).toEqual([['automatizaciones_probar_paso', { automatizacion: e, pasoId: e.pasos[0].id, entrada: 'ejemplo' }]]);
});

test('las pruebas aisladas no entran al historial del cliente ni entregan avisos', async () => {
  const d = doble(() => [a]); let entregas = 0;
  const store = crearStore(d.cliente, async () => { entregas++; }); await store.iniciar();
  d.emitir({ ...lista, prueba: true }); await new Promise(r => setTimeout(r, 0));
  expect(get(store).corridas).toEqual({}); expect(entregas).toBe(0);
  const entregar = crearEntrega({ avisosActivos: () => true, enviarAvisosSistema: async () => { entregas++; }, agregarMensajeChat: () => { entregas++; } });
  await entregar(a, { ...lista, prueba: true }); expect(entregas).toBe(0);
});

test('solicitud de aprobación envía únicamente el identificador y la huella', async () => {
  const d = doble();
  await d.cliente.aprobar('solicitud', 'sha256');
  await d.cliente.rechazar('solicitud');
  expect(d.llamadas).toEqual([
    ['automatizaciones_aprobar', { id: 'solicitud', huella: 'sha256' }],
    ['automatizaciones_rechazar', { id: 'solicitud' }],
  ]);
});

test('una corrida vuelve a estar en curso tras aprobar y un evento viejo no restaura la solicitud', async () => {
  const d = doble();
  const store = crearStore(d.cliente, async () => {});
  await store.iniciar();
  d.emitir({ ...c, revision: 2, estado: 'espera_aprobacion' });
  expect(get(store).corridas[a.id][0].estado).toBe('espera_aprobacion');
  d.emitir({ ...c, revision: 4, estado: 'corriendo' });
  d.emitir({ ...c, revision: 2, estado: 'espera_aprobacion' });
  expect(get(store).corridas[a.id][0].estado).toBe('corriendo');
});
