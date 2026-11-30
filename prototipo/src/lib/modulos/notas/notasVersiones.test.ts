import { expect, test } from 'bun:test';
import { copiarNotas, exportarNotas, leerNotas, guardarNotas } from './servicio';
import { leerVersiones, guardarVersion, eliminarVersion, conHistorialExclusivo } from './notasVersiones';
import { CLAVE_VERSIONES, MAX_TEXTO, MAX_TOTAL, seleccionarVersion, type HistorialNotas } from './modelo';

const exacto = '# áé ñ 🦋\r\n<script>alert(1)</script>\nFin\r\n';
function almacenInicial(valor?: string) {
  const datos = new Map<string, string>([['quimera:notas-rapidas:v1', 'Apunte previo']]);
  if (valor !== undefined) datos.set(CLAVE_VERSIONES, valor);
  return {
    datos, lecturas: 0, escrituras: 0, fallo: false,
    getItem(clave: string) { this.lecturas++; return datos.get(clave) ?? null; },
    setItem(clave: string, valor: string) {
      this.escrituras++;
      if (this.fallo) throw Error('Cuota agotada');
      datos.set(clave, valor);
    },
  };
}
function registro(texto = 'texto', id = 'id-1') {
  return { id, fecha: '2026-11-29T00:00:00.000Z', texto };
}
function sustituir(objeto: object, propiedad: string, valor: unknown) {
  const previo = Object.getOwnPropertyDescriptor(objeto, propiedad);
  Object.defineProperty(objeto, propiedad, { configurable: true, value: valor });
  return () => {
    if (previo) Object.defineProperty(objeto, propiedad, previo);
    else Reflect.deleteProperty(objeto, propiedad);
  };
}

test('una instalación con apunte v1 abre sin historial y no escribe al leer', () => {
  const almacen = almacenInicial();
  const restaurar = sustituir(globalThis, 'localStorage', almacen);
  try {
    expect(leerNotas()).toBe('Apunte previo');
    const historial = leerVersiones(almacen);
    expect(historial).toEqual({ versiones: [], error: '' });
    expect(almacen.escrituras).toBe(0);
    almacen.fallo = true;
    expect(guardarNotas(exacto)).toBe(false);
    almacen.fallo = false;
    const guardado = guardarVersion(historial, exacto, almacen);
    expect(guardado.versiones[0].texto).toBe(exacto);
    expect(almacen.datos.get('quimera:notas-rapidas:v1')).toBe('Apunte previo');
  } finally { restaurar(); }
});

test('guardado manual, vacío y duplicado; dos textos conservan Unicode y CRLF/LF exactos', () => {
  const almacen = almacenInicial();
  let historial = leerVersiones(almacen);
  expect(() => guardarVersion(historial, '', almacen)).toThrow('Escribe');
  historial = guardarVersion(historial, exacto, almacen);
  const primero = historial.versiones[0];
  expect(primero.id.length).toBeGreaterThan(0);
  expect(new Date(primero.fecha).toISOString()).toBe(primero.fecha);
  expect(() => guardarVersion(historial, exacto, almacen)).toThrow('ya existe');
  expect(almacen.escrituras).toBe(1);
  const segundo = exacto.replaceAll('\r\n', '\n');
  historial = guardarVersion(historial, segundo, almacen);
  expect(historial.versiones[0]).toBe(primero);
  expect(historial.versiones[1].id).not.toBe(primero.id);
  expect(leerVersiones(almacen)).toEqual(historial);
  expect(historial.versiones.map(v => new TextEncoder().encode(v.texto)))
    .toEqual([exacto, segundo].map(t => new TextEncoder().encode(t)));
});

test('límite de 10 sin expulsión automática', () => {
  const almacen = almacenInicial();
  let historial = leerVersiones(almacen);
  for (let i = 0; i < 10; i++) historial = guardarVersion(historial, `Versión ${i}`, almacen);
  const previo = almacen.datos.get(CLAVE_VERSIONES);
  expect(() => guardarVersion(historial, 'Once', almacen)).toThrow('10 versiones');
  expect(historial.versiones).toHaveLength(10);
  expect(almacen.datos.get(CLAVE_VERSIONES)).toBe(previo);
});

test('64 KiB por revisión y 256 KiB total, medidos como UTF-8 en el borde', () => {
  const almacen = almacenInicial();
  let historial = leerVersiones(almacen);
  const texto = '🦋'.repeat(MAX_TEXTO / 4);
  expect(new TextEncoder().encode(texto).byteLength).toBe(MAX_TEXTO);
  expect(() => guardarVersion(historial, texto + 'a', almacen)).toThrow('64 KiB');
  for (let i = 0; i < MAX_TOTAL / MAX_TEXTO; i++) {
    historial = guardarVersion(historial, texto.slice(0, -1) + String(i), almacen);
  }
  expect(historial.versiones.reduce((n, v) => n + new TextEncoder().encode(v.texto).byteLength, 0)).toBe(MAX_TOTAL);
  const previo = almacen.datos.get(CLAVE_VERSIONES);
  expect(() => guardarVersion(historial, 'a', almacen)).toThrow('256 KiB');
  expect(almacen.datos.get(CLAVE_VERSIONES)).toBe(previo);
  expect(leerVersiones(almacen)).toEqual(historial);
});

test('fallo de escritura conserva el historial y el almacenamiento', () => {
  const almacen = almacenInicial();
  const historial = guardarVersion(leerVersiones(almacen), exacto, almacen);
  const previo = almacen.datos.get(CLAVE_VERSIONES);
  almacen.fallo = true;
  expect(() => guardarVersion(historial, 'Otro borrador', almacen)).toThrow('No se pudo guardar');
  expect(historial.versiones.map(v => v.texto)).toEqual([exacto]);
  expect(almacen.datos.get(CLAVE_VERSIONES)).toBe(previo);
});

test('JSON, esquema, IDs, fechas, textos y límites inválidos bloquean escrituras', () => {
  const invalidos = [
    '', '{', 'null', '{}', '[null]', JSON.stringify([{}]),
    ...[undefined, null, 1, '', ' '].map(id => JSON.stringify([{ ...registro(), id }])),
    JSON.stringify([registro(), registro('otro')]),
    ...['ayer', '2026-02-30T00:00:00.000Z', '2026-11-29', 1, null].map(fecha => JSON.stringify([{ ...registro(), fecha }])),
    ...['', 42, null, {}].map(texto => JSON.stringify([{ ...registro(), texto }])),
    JSON.stringify([registro('ñ'.repeat(MAX_TEXTO / 2 + 1))]),
    JSON.stringify(Array.from({ length: 11 }, (_, i) => registro('a', String(i)))),
    JSON.stringify(Array.from({ length: 5 }, (_, i) => registro('a'.repeat(MAX_TEXTO), String(i)))),
  ];
  for (const dato of invalidos) {
    const almacen = almacenInicial(dato);
    const historial = leerVersiones(almacen);
    expect(historial.error).not.toBe('');
    expect(() => guardarVersion(historial, 'Nuevo', almacen)).toThrow();
    expect(() => eliminarVersion(historial, 'id-1', true, almacen)).toThrow();
    expect(almacen.escrituras).toBe(0);
    expect(almacen.datos.get(CLAVE_VERSIONES)).toBe(dato);
  }
});

test('almacenamiento inaccesible bloquea el historial sin propagar el error', () => {
  const almacen = { getItem: () => { throw Error('Denegado'); }, setItem: () => { throw Error('No escribir'); } };
  expect(leerVersiones(almacen).error).not.toBe('');
  const restaurar = sustituir(globalThis, 'localStorage', undefined);
  try { expect(leerVersiones().error).not.toBe(''); }
  finally { restaurar(); }
});

test('eliminar cancelado o rechazado conserva datos; éxito solo elimina la elegida', () => {
  const almacen = almacenInicial();
  let historial = guardarVersion(leerVersiones(almacen), exacto, almacen);
  historial = guardarVersion(historial, 'Otra', almacen);
  const id = historial.versiones[0].id;
  const previo = almacen.datos.get(CLAVE_VERSIONES);
  const escrituras = almacen.escrituras;
  expect(eliminarVersion(historial, id, false, almacen)).toBe(historial);
  expect(almacen.escrituras).toBe(escrituras);
  almacen.fallo = true;
  expect(() => eliminarVersion(historial, id, true, almacen)).toThrow();
  expect(almacen.datos.get(CLAVE_VERSIONES)).toBe(previo);
  expect(historial.versiones).toHaveLength(2);
  almacen.fallo = false;
  const siguiente = eliminarVersion(historial, id, true, almacen);
  expect(siguiente.versiones).toEqual([historial.versiones[1]]);
  expect(leerVersiones(almacen)).toEqual(siguiente);
  expect(almacen.datos.get('quimera:notas-rapidas:v1')).toBe('Apunte previo');
});

test('seleccionar, copiar y exportar usan la revisión exacta y no el borrador', async () => {
  const almacen = almacenInicial();
  const historial: HistorialNotas = guardarVersion(leerVersiones(almacen), exacto, almacen);
  const seleccion = seleccionarVersion(historial, historial.versiones[0].id)!;
  expect(seleccionarVersion(historial, 'inexistente')).toBeUndefined();
  let copiado = '';
  let blob: Blob | undefined;
  let revocada = false;
  let retirado = false;
  const enlace = { href: '', download: '', click() {}, remove() { retirado = true; } };
  const restaurar = [
    sustituir(globalThis, 'navigator', { clipboard: { writeText: async (texto: string) => { copiado = texto; } } }),
    sustituir(globalThis, 'document', { createElement: () => enlace, body: { appendChild() {} } }),
    sustituir(URL, 'createObjectURL', (valor: Blob) => { blob = valor; return 'blob:version'; }),
    sustituir(URL, 'revokeObjectURL', () => { revocada = true; }),
  ];
  try {
    await copiarNotas(seleccion.texto);
    exportarNotas(seleccion.texto, 'quimera-notas-version-1.md');
    expect(copiado).toBe(exacto);
    expect(new Uint8Array(await blob!.arrayBuffer())).toEqual(new TextEncoder().encode(exacto));
    expect(enlace.download).toBe('quimera-notas-version-1.md');
    expect(revocada && retirado).toBe(true);
    expect(almacen.datos.get('quimera:notas-rapidas:v1')).toBe('Apunte previo');
  } finally { restaurar.reverse().forEach(fn => fn()); }
});

test('dos escritores no pierden ni resucitan versiones con una copia obsoleta', () => {
  const almacen = almacenInicial();
  const a = leerVersiones(almacen), b = leerVersiones(almacen);
  const guardado = guardarVersion(a, 'A', almacen);
  expect(() => guardarVersion(b, 'B', almacen)).toThrow('otra ventana');
  expect(leerVersiones(almacen)).toEqual(guardado);
  const eliminado = eliminarVersion(guardado, guardado.versiones[0].id, true, almacen);
  expect(() => guardarVersion(guardado, 'B', almacen)).toThrow('Recarga');
  expect(() => eliminarVersion(guardado, guardado.versiones[0].id, true, almacen)).toThrow('Recarga');
  expect(leerVersiones(almacen)).toEqual(eliminado);
});

test('el bloqueo de origen serializa dos escritores y el segundo detecta su copia obsoleta', async () => {
  const almacen = almacenInicial(), a = leerVersiones(almacen), b = leerVersiones(almacen);
  let cola = Promise.resolve<unknown>(undefined);
  const restaurar = sustituir(globalThis, 'navigator', { locks: { request(clave: string, accion: () => unknown) {
    expect(clave).toBe(CLAVE_VERSIONES);
    const turno = cola.then(accion); cola = turno.catch(() => {}); return turno;
  } } });
  try {
    const resultados = await Promise.allSettled([
      conHistorialExclusivo(() => guardarVersion(a, 'A', almacen)),
      conHistorialExclusivo(() => guardarVersion(b, 'B', almacen)),
    ]);
    expect(resultados.map(r => r.status)).toEqual(['fulfilled', 'rejected']);
    expect(leerVersiones(almacen).versiones.map(v => v.texto)).toEqual(['A']);
  } finally { restaurar(); }
});
