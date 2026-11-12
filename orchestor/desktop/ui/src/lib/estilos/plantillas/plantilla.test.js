import { describe, expect, test } from 'bun:test';
import { deflateRawSync } from 'node:zlib';
import { cargarPlantilla, esquemaParaAgente, leerZip, rellenarPlantilla } from './plantilla.js';

const TABLA = (() => {
  const t = new Uint32Array(256);
  for (let n = 0; n < 256; n++) {
    let c = n;
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    t[n] = c >>> 0;
  }
  return t;
})();
const crc = b => { let c = 0xffffffff; for (const x of b) c = TABLA[(c ^ x) & 0xff] ^ (c >>> 8); return (c ^ 0xffffffff) >>> 0; };

/** Arma un zip a mano para poder fabricar nombres y metadatos maliciosos. */
function zip(entradas, { metodo = 0, attr = 0, flags = 0, tamReal } = {}) {
  const enc = new TextEncoder();
  const locales = [], centrales = [];
  let off = 0;
  for (const [nombre, contenido] of entradas) {
    const n = enc.encode(nombre);
    const datos = typeof contenido === 'string' ? enc.encode(contenido) : contenido;
    const comp = metodo === 8 ? new Uint8Array(deflateRawSync(datos)) : datos;
    const l = new Uint8Array(30 + n.length + comp.length);
    const lv = new DataView(l.buffer);
    lv.setUint32(0, 0x04034b50, true); lv.setUint16(6, flags, true); lv.setUint16(8, metodo, true);
    lv.setUint32(14, crc(datos), true); lv.setUint32(18, comp.length, true); lv.setUint32(22, tamReal ?? datos.length, true);
    lv.setUint16(26, n.length, true);
    l.set(n, 30); l.set(comp, 30 + n.length);
    const c = new Uint8Array(46 + n.length);
    const cv = new DataView(c.buffer);
    cv.setUint32(0, 0x02014b50, true); cv.setUint16(8, flags, true); cv.setUint16(10, metodo, true);
    cv.setUint32(16, crc(datos), true); cv.setUint32(20, comp.length, true); cv.setUint32(24, tamReal ?? datos.length, true);
    cv.setUint16(28, n.length, true); cv.setUint32(38, attr, true); cv.setUint32(42, off, true);
    c.set(n, 46);
    locales.push(l); centrales.push(c); off += l.length;
  }
  const tamCd = centrales.reduce((s, c) => s + c.length, 0);
  const e = new Uint8Array(22); const ev = new DataView(e.buffer);
  ev.setUint32(0, 0x06054b50, true); ev.setUint16(8, entradas.length, true); ev.setUint16(10, entradas.length, true);
  ev.setUint32(12, tamCd, true); ev.setUint32(16, off, true);
  const salida = new Uint8Array(off + tamCd + 22);
  let p = 0;
  for (const parte of [...locales, ...centrales, e]) { salida.set(parte, p); p += parte.length; }
  return salida;
}

const HTML = '<!doctype html><html lang="es"><head><meta charset="utf-8"><title>{{titulo}}</title><style>.a{color:red}</style></head><body><h1>{{titulo}}</h1><p>{{resumen}}</p><a href="{{enlace}}">ver</a></body></html>';
const MANIFIESTO = JSON.stringify({ nombre: 'Demo', version: 1, campos: { titulo: { descripcion: 'Título', max: 40 }, resumen: {}, enlace: { max: 100 } } });
const buenos = () => [['plantilla.json', MANIFIESTO], ['index.html', HTML]];
const rechaza = async (promesa, texto) => { await expect(promesa).rejects.toThrow(texto); };

describe('plantillas zip', () => {
  test('carga y rellena una plantilla válida (almacenada y deflate)', async () => {
    for (const metodo of [0, 8]) {
      const p = await cargarPlantilla(zip(buenos(), { metodo }));
      expect(p.manifiesto.nombre).toBe('Demo');
      const doc = rellenarPlantilla(p, { titulo: 'Hola', resumen: 'Texto', enlace: 'https://ejemplo.com/x' });
      expect(doc).toContain('<h1>Hola</h1>');
      expect(doc).toContain('href="https://ejemplo.com/x"');
    }
  });

  test('escapa HTML en los valores y no reinterpreta marcadores insertados', async () => {
    const p = await cargarPlantilla(zip(buenos()));
    const doc = rellenarPlantilla(p, { titulo: '<script>alert(1)</script>', resumen: '{{titulo}} & "x"', enlace: 'https://a.com' });
    expect(doc).not.toContain('<script>');
    expect(doc).toContain('&lt;script&gt;');
    expect(doc).toContain('<p>{{titulo}} &amp; &quot;x&quot;</p>');
  });

  test('el candado final rechaza URLs peligrosas en href', async () => {
    const p = await cargarPlantilla(zip(buenos()));
    for (const enlace of ['javascript:alert(1)', ' JaVa\tScRiPt:alert(1)', 'data:text/html,x', 'https://a.com/?a=1&b=2']) {
      expect(() => rellenarPlantilla(p, { titulo: 't', resumen: 'r', enlace })).toThrow('URL href no permitida');
    }
  });

  test('valida el relleno: faltantes, extras, tipos, largo y control', async () => {
    const p = await cargarPlantilla(zip(buenos()));
    const ok = { titulo: 't', resumen: 'r', enlace: 'https://a.com' };
    expect(() => rellenarPlantilla(p, { ...ok, extra: 'x' })).toThrow('campo desconocido');
    expect(() => rellenarPlantilla(p, { titulo: 't', resumen: 'r' })).toThrow('debe ser texto');
    expect(() => rellenarPlantilla(p, { ...ok, titulo: 5 })).toThrow('debe ser texto');
    expect(() => rellenarPlantilla(p, { ...ok, titulo: 'x'.repeat(41) })).toThrow('supera 40');
    expect(() => rellenarPlantilla(p, { ...ok, titulo: 'a\u0000b' })).toThrow('control');
    expect(() => rellenarPlantilla(p, [])).toThrow('objeto');
  });

  test('rechaza zip-slip y rutas peligrosas', async () => {
    for (const nombre of ['../index.html', '../../etc/passwd', '/etc/passwd', 'C:/x.html', 'a\\..\\b.html', 'sub/index.html', './index.html', 'index.html/', 'a\0b']) {
      await rechaza(cargarPlantilla(zip([['plantilla.json', MANIFIESTO], [nombre, HTML]])), 'Plantilla:');
    }
  });

  test('rechaza archivos extra, duplicados y faltantes', async () => {
    await rechaza(cargarPlantilla(zip([...buenos(), ['extra.js', 'alert(1)']])), 'cantidad de archivos');
    await rechaza(cargarPlantilla(zip([['plantilla.json', MANIFIESTO], ['plantilla.json', MANIFIESTO]])), 'duplicado');
    await rechaza(cargarPlantilla(zip([['plantilla.json', MANIFIESTO], ['INDEX.html', HTML]])), 'no permitido');
    await rechaza(cargarPlantilla(zip([['index.html', HTML]])), 'falta plantilla.json');
  });

  test('rechaza cifrado, enlaces simbólicos, zip64 y datos corruptos', async () => {
    await rechaza(cargarPlantilla(zip(buenos(), { flags: 1 })), 'cifrado');
    await rechaza(cargarPlantilla(zip(buenos(), { attr: 0xa1ff << 16 })), 'simbólico');
    const bytes = zip(buenos());
    const v = new DataView(bytes.buffer);
    v.setUint16(bytes.length - 12, 0xffff, true);
    await rechaza(cargarPlantilla(bytes), 'zip64');
    const roto = zip(buenos()); roto[46] ^= 0xff;
    await rechaza(cargarPlantilla(roto), 'CRC');
    await rechaza(cargarPlantilla(new Uint8Array(10)), 'zip inválido');
    await rechaza(cargarPlantilla(new Uint8Array(600 * 1024)), 'demasiado grande');
  });

  test('rechaza bombas: tamaño declarado menor que el real', async () => {
    const grande = zip([['plantilla.json', MANIFIESTO], ['index.html', HTML + ' '.repeat(5000)]], { metodo: 8, tamReal: 100 });
    await rechaza(cargarPlantilla(grande), 'mayor que lo declarado');
    await rechaza(leerZip(zip([['plantilla.json', MANIFIESTO], ['index.html', 'x'.repeat(300 * 1024)]], { metodo: 8 })), 'demasiado grande');
  });

  test('valida marcadores y manifiesto', async () => {
    const con = (html, manifiesto = MANIFIESTO) => cargarPlantilla(zip([['plantilla.json', manifiesto], ['index.html', html]]));
    await rechaza(con(HTML.replace('{{resumen}}', '{{otro}}')), 'no está en plantilla.json');
    await rechaza(con(HTML.replace('<p>{{resumen}}</p>', '')), 'no aparece en el HTML');
    await rechaza(con(HTML.replace('{{resumen}}', '{{Mal Nombre}}')), 'marcador inválido');
    await rechaza(con(HTML.replace('{{resumen}}', '{{resumen')), 'mal formadas');
    await rechaza(con(HTML.replace('.a{color:red}', '.a{color:{{titulo}}}')), 'dentro de <style>');
    await rechaza(con(HTML, '{no json'), 'JSON válido');
    await rechaza(con(HTML, JSON.stringify({ nombre: 'x', version: 2, campos: { a: {} } })), 'versión');
    await rechaza(con(HTML, JSON.stringify({ nombre: 'x', version: 1, campos: { 'A-b': {} } })), 'nombre de campo');
    await rechaza(con(HTML, JSON.stringify({ nombre: 'x', version: 1, campos: { titulo: { max: 99999 } } })), 'max inválido');
  });

  test('el validador de la instalación rechaza HTML prohibido y marcadores en etiquetas', async () => {
    const man = JSON.stringify({ nombre: 'x', version: 1, campos: { a: {} } });
    const con = html => cargarPlantilla(zip([['plantilla.json', man], ['index.html', html]]));
    await rechaza(con('<!doctype html><html><body><script>{{a}}</script></body></html>'), 'etiqueta <script> prohibida');
    await rechaza(con('<!doctype html><html><body><p onclick="x()">{{a}}</p></body></html>'), 'atributo onclick prohibido');
    await rechaza(con('<!doctype html><html><body><{{a}}>x</{{a}}></body></html>'), 'HTML libre: etiqueta <x> prohibida');
    await rechaza(con('<!doctype html><html><body><a href="javascript:x">{{a}}</a></body></html>'), 'URL href no permitida');
  });

  test('esquemaParaAgente lista los campos con su límite', async () => {
    const p = await cargarPlantilla(zip(buenos()));
    const esquema = JSON.parse(esquemaParaAgente(p.manifiesto));
    expect(Object.keys(esquema)).toEqual(['titulo', 'resumen', 'enlace']);
    expect(esquema.titulo).toContain('máx. 40');
  });
});
