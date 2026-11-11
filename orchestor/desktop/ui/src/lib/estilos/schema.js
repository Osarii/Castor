/**
 * @fileoverview Esquema y validación de Style Packs para Castor Estilos.
 * Define la estructura de datos que representa un sistema de diseño empaquetado
 * para que los agentes de IA lo utilicen al generar código frontend.
 */

export const LICENCIAS_VALIDAS = Object.freeze(['personal', 'comercial', 'agencia']);

const HEX_COLOR_RE = /^#([0-9a-f]{3}|[0-9a-f]{6}|[0-9a-f]{8})$/i;
const ID_RE = /^[a-z0-9]+(?:-[a-z0-9]+)*$/;

/**
 * Normaliza una cadena de color hexadecimal a formato #rrggbb en minúsculas.
 * Si no es un hex válido, devuelve la cadena en minúsculas y sin espacios.
 * @param {string} color
 * @returns {string}
 */
export function normalizarHex(color) {
  if (typeof color !== 'string') return '';
  const limpio = color.trim().toLowerCase();
  if (!HEX_COLOR_RE.test(limpio)) return limpio;
  if (limpio.length === 4) {
    // #rgb -> #rrggbb
    return `#${limpio[1]}${limpio[1]}${limpio[2]}${limpio[2]}${limpio[3]}${limpio[3]}`;
  }
  if (limpio.length === 9) {
    // #rrggbbaa -> recortar alfa si es ff, o dejar primeros 7
    return limpio.slice(0, 7);
  }
  return limpio;
}

/**
 * Valida un objeto Style Pack contra el esquema oficial de Castor Estilos.
 * @param {unknown} pack
 * @returns {{ valido: boolean, errores: string[] }}
 */
export function validarStylePack(pack) {
  const errores = [];

  if (!pack || typeof pack !== 'object' || Array.isArray(pack)) {
    return { valido: false, errores: ['El Style Pack debe ser un objeto.'] };
  }

  // 1. Metadatos principales
  if (typeof pack.id !== 'string' || !ID_RE.test(pack.id)) {
    errores.push('El campo "id" es obligatorio y debe contener solo minúsculas, números y guiones (ej. "castor-minimal").');
  }

  if (typeof pack.nombre !== 'string' || pack.nombre.trim().length === 0) {
    errores.push('El campo "nombre" es obligatorio y no puede estar vacío.');
  }

  if (typeof pack.autor !== 'string' || pack.autor.trim().length === 0) {
    errores.push('El campo "autor" es obligatorio y no puede estar vacío.');
  }

  if (!LICENCIAS_VALIDAS.includes(pack.licencia)) {
    errores.push(`El campo "licencia" debe ser una de: ${LICENCIAS_VALIDAS.join(', ')}.`);
  }

  if (typeof pack.precio_usd !== 'number' || Number.isNaN(pack.precio_usd) || pack.precio_usd < 0) {
    errores.push('El campo "precio_usd" debe ser un número mayor o igual a 0.');
  }

  if (typeof pack.descripcion !== 'string' || pack.descripcion.trim().length < 10) {
    errores.push('El campo "descripcion" debe contener al menos 10 caracteres explicativos.');
  }

  // 2. Tokens
  if (!pack.tokens || typeof pack.tokens !== 'object' || Array.isArray(pack.tokens)) {
    errores.push('El campo "tokens" es obligatorio y debe ser un objeto.');
  } else {
    const { colores, fuentes, espaciado, radios, ancho_maximo } = pack.tokens;

    // Colores
    if (!colores || typeof colores !== 'object' || Array.isArray(colores)) {
      errores.push('El campo "tokens.colores" debe ser un objeto con colores semánticos y lista de permitidos.');
    } else {
      if (!Array.isArray(colores.permitidos) || colores.permitidos.length < 3) {
        errores.push('El campo "tokens.colores.permitidos" debe ser una lista de al menos 3 colores hexadecimales.');
      } else {
        for (const col of colores.permitidos) {
          if (typeof col !== 'string' || !HEX_COLOR_RE.test(col.trim())) {
            errores.push(`El color "${col}" en "tokens.colores.permitidos" no es un código hexadecimal válido (#rgb o #rrggbb).`);
            break;
          }
        }
      }
    }

    // Fuentes
    if (!fuentes || typeof fuentes !== 'object' || Array.isArray(fuentes)) {
      errores.push('El campo "tokens.fuentes" debe ser un objeto.');
    } else {
      if (!Array.isArray(fuentes.permitidas) || fuentes.permitidas.length === 0) {
        errores.push('El campo "tokens.fuentes.permitidas" debe contener al menos una familia tipográfica permitida.');
      }
    }

    // Escala de espaciado
    if (!Array.isArray(espaciado) || espaciado.length < 3) {
      errores.push('El campo "tokens.espaciado" debe ser un arreglo de números (px) con al menos 3 escalones.');
    } else {
      const valoresInvalidos = espaciado.filter((v) => typeof v !== 'number' || v < 0 || Number.isNaN(v));
      if (valoresInvalidos.length > 0) {
        errores.push('Todos los valores de "tokens.espaciado" deben ser números no negativos.');
      }
    }

    // Radios
    if (!Array.isArray(radios) || radios.length < 2) {
      errores.push('El campo "tokens.radios" debe ser un arreglo de números (px) con al menos 2 valores de radio.');
    } else {
      const radiosInvalidos = radios.filter((v) => typeof v !== 'number' || v < 0 || Number.isNaN(v));
      if (radiosInvalidos.length > 0) {
        errores.push('Todos los valores de "tokens.radios" deben ser números no negativos.');
      }
    }

    // Ancho máximo del contenido
    if (typeof ancho_maximo !== 'number' || Number.isNaN(ancho_maximo) || ancho_maximo <= 0) {
      errores.push('El campo "tokens.ancho_maximo" debe ser un número positivo que defina los píxeles máximos del contenedor.');
    }
  }

  // 3. Reglas
  if (!pack.reglas || typeof pack.reglas !== 'object' || Array.isArray(pack.reglas)) {
    errores.push('El campo "reglas" es obligatorio y debe ser un objeto.');
  } else {
    if (!Array.isArray(pack.reglas.verificables) || pack.reglas.verificables.length === 0) {
      errores.push('El campo "reglas.verificables" debe ser una lista con al menos una regla comprobable.');
    }
    if (!Array.isArray(pack.reglas.evitar) || pack.reglas.evitar.length === 0) {
      errores.push('El campo "reglas.evitar" debe ser una lista con al menos una restricción que el agente debe evitar.');
    }
  }

  // 4. Ejemplo
  if (typeof pack.ejemplo !== 'string' || pack.ejemplo.trim().length === 0) {
    errores.push('El campo "ejemplo" es obligatorio y debe contener un fragmento HTML/CSS representativo.');
  }

  return {
    valido: errores.length === 0,
    errores,
  };
}
