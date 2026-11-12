// Plantillas en zip con marcadores {{campo}}.
//
// Un zip trae solo dos archivos: `plantilla.json` (manifiesto con los campos) e `index.html`.
// El agente devuelve un JSON pequeño {campo: "texto"}; los valores se escapan como texto y el
// documento final pasa por `validarHtmlLibre`, que es el candado de seguridad. El zip nunca se
// extrae a disco: se lee en memoria, por eso zip-slip se rechaza por nombre y no por ruta.

import { escaparHtml } from './escape.js';
import { validarHtmlLibre } from './validador-html.js';

export const LIMITES = Object.freeze({
  bytesZip: 512 * 1024,
  bytesArchivo: 256 * 1024,
  campos: 40,
  maxCampoPorOmision: 500,
  maxCampo: 2000,
});

const ARCHIVOS_PERMITIDOS = new Set(['plantilla.json', 'index.html']);
const CLAVE = /^[a-z][a-z0-9_]{0,31}$/;
const MARCADOR = /\{\{\s*([^{}]*?)\s*\}\}/g;

function fallo(mensaje) {
  throw new Error(`Plantilla: ${mensaje}.`);
}

const TABLA_CRC = (() => {
  const t = new Uint32Array(256);
  for (let n = 0; n < 256; n++) {
    let c = n;
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    t[n] = c >>> 0;
  }
  return t;
})();

function crc32(bytes) {
  let c = 0xffffffff;
  for (const b of bytes) c = TABLA_CRC[(c ^ b) & 0xff] ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
}

function nombreSeguro(nombre) {
  if (nombre.includes('\0')) fallo('nombre de archivo con byte nulo');
  if (nombre.includes('\\')) fallo(`ruta con barra invertida rechazada (${nombre})`);
  if (nombre.startsWith('/') || /^[a-z]:/i.test(nombre)) fallo(`ruta absoluta rechazada (${nombre})`);
  if (nombre.split('/').some(parte => parte === '..' || parte === '.')) fallo(`ruta con «..» rechazada (${nombre})`);
  if (nombre.endsWith('/') || nombre.includes('/')) fallo(`no se permiten carpetas (${nombre})`);
  if (!ARCHIVOS_PERMITIDOS.has(nombre)) fallo(`archivo no permitido (${nombre})`);
}

async function inflarRaw(datos, tamanoDeclarado) {
  const flujo = new Blob([datos]).stream().pipeThrough(new DecompressionStream('deflate-raw'));
  const lector = flujo.getReader();
  const partes = [];
  let total = 0;
  for (;;) {
    const { done, value } = await lector.read();
    if (done) break;
    total += value.length;
    if (total > tamanoDeclarado || total > LIMITES.bytesArchivo) {
      await lector.cancel();
      fallo('archivo descomprimido mayor que lo declarado');
    }
    partes.push(value);
  }
  const salida = new Uint8Array(total);
  let pos = 0;
  for (const p of partes) {
    salida.set(p, pos);
    pos += p.length;
  }
  return salida;
}

/**
 * Lee un zip en memoria. Devuelve { 'plantilla.json': Uint8Array, 'index.html': Uint8Array }.
 * Rechaza zip64, cifrado, enlaces simbólicos, nombres fuera de la lista, duplicados,
 * métodos distintos de almacenado/deflate, tamaños falsos y CRC incorrecto.
 */
export async function leerZip(entrada) {
  const bytes = entrada instanceof Uint8Array ? entrada : new Uint8Array(entrada);
  if (bytes.length > LIMITES.bytesZip) fallo('zip demasiado grande');
  if (bytes.length < 22) fallo('zip inválido');
  const v = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  let eocd = -1;
  for (let i = bytes.length - 22; i >= Math.max(0, bytes.length - 22 - 65535); i--) {
    if (v.getUint32(i, true) === 0x06054b50) { eocd = i; break; }
  }
  if (eocd < 0) fallo('zip inválido (sin directorio central)');
  const total = v.getUint16(eocd + 10, true);
  const tamCd = v.getUint32(eocd + 12, true);
  const offCd = v.getUint32(eocd + 16, true);
  if (total === 0xffff || tamCd === 0xffffffff || offCd === 0xffffffff) fallo('zip64 no soportado');
  if (v.getUint16(eocd + 4, true) !== 0 || v.getUint16(eocd + 6, true) !== 0) fallo('zip en varios discos no soportado');
  if (total === 0 || total > ARCHIVOS_PERMITIDOS.size) fallo('cantidad de archivos inválida');
  if (offCd + tamCd > eocd) fallo('directorio central fuera de rango');

  const decodificador = new TextDecoder('utf-8', { fatal: true });
  const salida = {};
  const vistos = new Set();
  let p = offCd;
  for (let n = 0; n < total; n++) {
    if (p + 46 > eocd || v.getUint32(p, true) !== 0x02014b50) fallo('directorio central dañado');
    const flags = v.getUint16(p + 8, true);
    const metodo = v.getUint16(p + 10, true);
    const crc = v.getUint32(p + 16, true);
    const tamComp = v.getUint32(p + 20, true);
    const tamReal = v.getUint32(p + 24, true);
    const lonNombre = v.getUint16(p + 28, true);
    const lonExtra = v.getUint16(p + 30, true);
    const lonCom = v.getUint16(p + 32, true);
    const attrExterno = v.getUint32(p + 38, true);
    const offLocal = v.getUint32(p + 42, true);
    if (p + 46 + lonNombre > eocd) fallo('directorio central dañado');
    let nombre;
    try { nombre = decodificador.decode(bytes.subarray(p + 46, p + 46 + lonNombre)); } catch { fallo('nombre de archivo no es UTF-8'); }
    p += 46 + lonNombre + lonExtra + lonCom;

    nombreSeguro(nombre);
    const clave = nombre.toLowerCase();
    if (vistos.has(clave)) fallo(`archivo duplicado (${nombre})`);
    vistos.add(clave);
    if (flags & 0x1 || flags & 0x40) fallo('zip cifrado no soportado');
    if ((attrExterno >>> 16 & 0xf000) === 0xa000) fallo(`enlace simbólico rechazado (${nombre})`);
    if (metodo !== 0 && metodo !== 8) fallo(`método de compresión ${metodo} no soportado`);
    if (tamReal > LIMITES.bytesArchivo) fallo(`${nombre} demasiado grande`);

    if (offLocal + 30 > offCd || v.getUint32(offLocal, true) !== 0x04034b50) fallo('encabezado local dañado');
    const lonNomLocal = v.getUint16(offLocal + 26, true);
    const lonExtLocal = v.getUint16(offLocal + 28, true);
    let nomLocal;
    try { nomLocal = decodificador.decode(bytes.subarray(offLocal + 30, offLocal + 30 + lonNomLocal)); } catch { fallo('nombre local no es UTF-8'); }
    if (nomLocal !== nombre) fallo('nombre local distinto del directorio central');
    const ini = offLocal + 30 + lonNomLocal + lonExtLocal;
    if (ini + tamComp > offCd) fallo('datos fuera de rango');
    const comprimido = bytes.subarray(ini, ini + tamComp);
    let datos;
    if (metodo === 0) {
      if (tamComp !== tamReal) fallo(`${nombre}: tamaño almacenado inconsistente`);
      datos = comprimido;
    } else {
      datos = await inflarRaw(comprimido, tamReal);
    }
    if (datos.length !== tamReal) fallo(`${nombre}: tamaño real distinto del declarado`);
    if (crc32(datos) !== crc) fallo(`${nombre}: CRC incorrecto`);
    salida[nombre] = datos;
  }
  for (const requerido of ARCHIVOS_PERMITIDOS) if (!salida[requerido]) fallo(`falta ${requerido}`);
  return salida;
}

function marcadores(texto) {
  const claves = new Set();
  for (const m of texto.matchAll(MARCADOR)) {
    if (!CLAVE.test(m[1])) fallo(`marcador inválido {{${m[1]}}}`);
    claves.add(m[1]);
  }
  // Una «{{» o «}}» que no formó marcador completo es un error, no texto literal.
  if (texto.replace(MARCADOR, '').match(/\{\{|\}\}/)) fallo('llaves dobles sin cerrar o mal formadas');
  return claves;
}

function validarManifiesto(crudo) {
  let m;
  try { m = JSON.parse(crudo); } catch { fallo('plantilla.json no es JSON válido'); }
  if (!m || typeof m !== 'object' || Array.isArray(m)) fallo('plantilla.json debe ser un objeto');
  if (typeof m.nombre !== 'string' || !m.nombre.trim() || m.nombre.length > 80) fallo('nombre de plantilla inválido');
  if (m.version !== 1) fallo('versión de plantilla no soportada');
  if (!m.campos || typeof m.campos !== 'object' || Array.isArray(m.campos)) fallo('campos inválidos');
  const claves = Object.keys(m.campos);
  if (!claves.length || claves.length > LIMITES.campos) fallo('cantidad de campos inválida');
  const campos = {};
  for (const k of claves) {
    if (!CLAVE.test(k)) fallo(`nombre de campo inválido (${k})`);
    const c = m.campos[k];
    if (!c || typeof c !== 'object' || Array.isArray(c)) fallo(`campo ${k} inválido`);
    const max = c.max ?? LIMITES.maxCampoPorOmision;
    if (!Number.isInteger(max) || max < 1 || max > LIMITES.maxCampo) fallo(`max inválido en ${k}`);
    if (c.descripcion !== undefined && (typeof c.descripcion !== 'string' || c.descripcion.length > 200)) fallo(`descripción inválida en ${k}`);
    campos[k] = { descripcion: c.descripcion ?? '', max };
  }
  return { nombre: m.nombre.trim(), version: 1, campos };
}

/** Carga y valida un zip de plantilla. El HTML con marcadores ya queda validado. */
export async function cargarPlantilla(zip) {
  const archivos = await leerZip(zip);
  const decodificador = new TextDecoder('utf-8', { fatal: true });
  let html, crudo;
  try {
    html = decodificador.decode(archivos['index.html']);
    crudo = decodificador.decode(archivos['plantilla.json']);
  } catch { fallo('los archivos deben ser UTF-8'); }
  const manifiesto = validarManifiesto(crudo);

  const usados = marcadores(html);
  for (const k of usados) if (!manifiesto.campos[k]) fallo(`el HTML usa {{${k}}} que no está en plantilla.json`);
  for (const k of Object.keys(manifiesto.campos)) if (!usados.has(k)) fallo(`el campo ${k} no aparece en el HTML`);
  for (const bloque of html.matchAll(/<style[\s>][\s\S]*?<\/style\s*>/gi)) {
    if (bloque[0].includes('{{')) fallo('no se permiten marcadores dentro de <style>');
  }
  // Candado en la instalación: la estructura debe ser válida aun con los marcadores resueltos.
  validarHtmlLibre(html.replace(MARCADOR, 'x'));
  return { manifiesto, html };
}

/** Esqueleto del JSON que debe devolver el agente, para incluirlo en su prompt. */
export function esquemaParaAgente(manifiesto) {
  const salida = {};
  for (const [k, c] of Object.entries(manifiesto.campos)) salida[k] = c.descripcion ? `${c.descripcion} (máx. ${c.max} caracteres)` : `texto (máx. ${c.max} caracteres)`;
  return JSON.stringify(salida, null, 2);
}

/**
 * Rellena la plantilla con el JSON del agente. Cada valor se escapa como texto y el documento
 * final se vuelve a validar con `validarHtmlLibre`: si algo no pasa, no se devuelve nada.
 */
export function rellenarPlantilla(plantilla, valores) {
  if (!valores || typeof valores !== 'object' || Array.isArray(valores)) fallo('el relleno debe ser un objeto JSON');
  const esperados = Object.keys(plantilla.manifiesto.campos);
  for (const k of Object.keys(valores)) if (!esperados.includes(k)) fallo(`campo desconocido en el relleno (${k})`);
  for (const k of esperados) {
    const valor = valores[k];
    if (typeof valor !== 'string') fallo(`el campo ${k} debe ser texto`);
    if (valor.length > plantilla.manifiesto.campos[k].max) fallo(`el campo ${k} supera ${plantilla.manifiesto.campos[k].max} caracteres`);
    if (/[\u0000-\u0008\u000b\u000c\u000e-\u001f\u007f]/.test(valor)) fallo(`el campo ${k} tiene caracteres de control`);
  }
  // Una sola pasada: lo insertado nunca se vuelve a interpretar como marcador.
  const documento = plantilla.html.replace(MARCADOR, (_, k) => escaparHtml(valores[k]));
  validarHtmlLibre(documento);
  return documento;
}
