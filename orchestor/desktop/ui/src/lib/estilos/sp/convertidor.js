/**
 * @fileoverview Conversión bidireccional entre Style Packs en formato JSON (packs.js)
 * y el formato compacto .sp.
 */

import { serializeSp } from './parser.js';

/**
 * Convierte un objeto Style Pack JSON al AST y texto plano .sp.
 * @param {import('../packs.js').StylePack} packJson
 * @param {{ incluirComponentes?: boolean }} [opciones]
 * @returns {string} Contenido textual en formato .sp
 */
export function convertirPackJsonASp(packJson, opciones = {}) {
  const { incluirComponentes = true } = opciones;

  const ast = {
    version: 1,
    id: packJson.id,
    nombre: packJson.nombre,
    autor: packJson.autor,
    licencia: packJson.licencia,
    precio: packJson.precio_usd,
    descripcion: packJson.descripcion,
    incluye: incluirComponentes ? ['componentes'] : [],
    tokens: {},
    componentes: {},
    aliasMap: {},
    reglas: [...(packJson.reglas?.verificables || [])],
    evitar: [...(packJson.reglas?.evitar || [])],
  };

  const tok = packJson.tokens || {};

  // Colores
  if (tok.colores) {
    if (tok.colores.fondo) ast.tokens['color.fondo'] = tok.colores.fondo;
    if (tok.colores.superficie) ast.tokens['color.superficie'] = tok.colores.superficie;
    if (tok.colores.borde) ast.tokens['color.borde'] = tok.colores.borde;
    if (tok.colores.texto) ast.tokens['color.texto'] = tok.colores.texto;
    if (tok.colores.texto_atenuado) ast.tokens['color.texto_atenuado'] = tok.colores.texto_atenuado;
    if (tok.colores.primario) ast.tokens['color.primario'] = tok.colores.primario;
    if (tok.colores.secundario) ast.tokens['color.secundario'] = tok.colores.secundario;
    if (tok.colores.acento) ast.tokens['color.acento'] = tok.colores.acento;
    if (Array.isArray(tok.colores.permitidos)) {
      ast.tokens['color.permitidos'] = tok.colores.permitidos.join(',');
    }
  }

  // Fuentes
  if (tok.fuentes) {
    if (tok.fuentes.principal) ast.tokens['fuente.principal'] = tok.fuentes.principal;
    if (tok.fuentes.encabezados) ast.tokens['fuente.encabezados'] = tok.fuentes.encabezados;
    if (tok.fuentes.codigo) ast.tokens['fuente.codigo'] = tok.fuentes.codigo;
    if (Array.isArray(tok.fuentes.permitidas)) {
      ast.tokens['fuente.permitidas'] = tok.fuentes.permitidas.join(',');
    }
  }

  // Escalas de espaciado
  if (Array.isArray(tok.espaciado)) {
    ast.tokens['espaciado'] = tok.espaciado.join(',');
    // Mapeo semántico de escalones comunes
    const esp = tok.espaciado.filter((n) => n > 0);
    if (esp.length > 0) ast.tokens['espacio.1'] = `${esp[0]}px`;
    if (esp.length > 1) ast.tokens['espacio.2'] = `${esp[1]}px`;
    if (esp.length > 2) ast.tokens['espacio.3'] = `${esp[2]}px`;
    if (esp.length > 3) ast.tokens['espacio.4'] = `${esp[3]}px`;
    if (esp.length > 4) ast.tokens['espacio.6'] = `${esp[4]}px`;
    if (esp.length > 5) ast.tokens['espacio.8'] = `${esp[5]}px`;
  }

  // Radios
  if (Array.isArray(tok.radios)) {
    ast.tokens['radios'] = tok.radios.join(',');
    const rads = tok.radios.filter((n) => n > 0 && n < 999);
    const radMax = Math.max(...tok.radios);
    if (rads.length > 0) ast.tokens['radio.s'] = `${rads[0]}px`;
    if (rads.length > 1) ast.tokens['radio.m'] = `${rads[Math.floor(rads.length / 2)]}px`;
    if (rads.length > 0) ast.tokens['radio.l'] = `${rads[rads.length - 1]}px`;
    if (radMax >= 999) {
      ast.tokens['radio.pill'] = `${radMax}px`;
    } else {
      ast.tokens['radio.pill'] = `${rads[rads.length - 1] || 4}px`;
    }
  }

  // Ancho máximo
  if (tok.ancho_maximo) {
    ast.tokens['ancho.max'] = `${tok.ancho_maximo}px`;
    ast.tokens['ancho_maximo'] = String(tok.ancho_maximo);
  }

  return serializeSp(ast);
}

/**
 * Convierte un AST .sp de vuelta a un objeto Style Pack compatible con el esquema JSON.
 * @param {Object} spAst
 * @param {string} [ejemploFallback]
 * @returns {import('../packs.js').StylePack}
 */
export function convertirSpAPackJson(spAst, ejemploFallback = '') {
  const tok = spAst.tokens || {};

  // Colores permitidos
  let permitidosColores = [];
  if (tok['color.permitidos']) {
    permitidosColores = tok['color.permitidos'].split(',').map((c) => c.trim());
  } else {
    // Si no está explícito, recolectar los valores color.* que sean hex
    for (const [k, v] of Object.entries(tok)) {
      if (k.startsWith('color.') && /^#[0-9a-fA-F]{3,8}$/.test(v)) {
        permitidosColores.push(v);
      }
    }
  }

  // Fuentes permitidas
  let permitidasFuentes = [];
  if (tok['fuente.permitidas']) {
    permitidasFuentes = tok['fuente.permitidas'].split(',').map((f) => f.trim());
  }

  // Espaciado
  let espaciado = [0, 4, 8, 12, 16, 24, 32, 48, 64];
  if (tok['espaciado']) {
    espaciado = tok['espaciado'].split(',').map((n) => parseInt(n.trim(), 10));
  }

  // Radios
  let radios = [0, 4, 6, 8, 9999];
  if (tok['radios']) {
    radios = tok['radios'].split(',').map((n) => parseInt(n.trim(), 10));
  }

  // Ancho máximo
  let anchoMax = 1040;
  if (tok['ancho_maximo']) {
    anchoMax = parseInt(tok['ancho_maximo'], 10);
  } else if (tok['ancho.max']) {
    anchoMax = parseInt(tok['ancho.max'], 10);
  }

  return {
    id: spAst.id,
    nombre: spAst.nombre,
    autor: spAst.autor,
    licencia: spAst.licencia,
    precio_usd: spAst.precio,
    descripcion: spAst.descripcion,
    tokens: {
      colores: {
        fondo: tok['color.fondo'] || '#ffffff',
        superficie: tok['color.superficie'] || '#ffffff',
        borde: tok['color.borde'] || '#e5e7eb',
        texto: tok['color.texto'] || '#111827',
        texto_atenuado: tok['color.texto_atenuado'] || '#6b7280',
        primario: tok['color.primario'] || '#18181b',
        secundario: tok['color.secundario'] || '#f3f4f6',
        acento: tok['color.acento'] || '#2563eb',
        permitidos: permitidosColores,
      },
      fuentes: {
        principal: tok['fuente.principal'] || "Inter, sans-serif",
        encabezados: tok['fuente.encabezados'] || tok['fuente.principal'] || "Inter, sans-serif",
        codigo: tok['fuente.codigo'] || "monospace",
        permitidas: permitidasFuentes,
      },
      espaciado,
      radios,
      ancho_maximo: anchoMax,
    },
    reglas: {
      verificables: [...(spAst.reglas || [])],
      evitar: [...(spAst.evitar || [])],
    },
    ejemplo: ejemploFallback,
  };
}
