/**
 * Parsea una línea de parámetros con soporte para comillas y sub-componentes.
 * Ejemplo: titulo="Hola mundo" cta=button.primary("Ir", href="#go")
 * @param {string} str
 * @param {number} numLinea
 * @returns {Record<string, string>}
 */
export function parsearParametros(str, numLinea) {
  const params = {};
  if (!str) return params;

  let i = 0;
  const len = str.length;

  while (i < len) {
    // Saltar espacios
    while (i < len && /\s/.test(str[i])) i++;
    if (i >= len) break;

    // Leer clave
    let clave = '';
    while (i < len && /[a-zA-Z0-9_.-]/.test(str[i])) {
      clave += str[i];
      i++;
    }

    if (!clave) {
      i++;
      continue;
    }

    // Saltar espacios antes del '='
    while (i < len && /\s/.test(str[i])) i++;

    if (i < len && str[i] === '=') {
      i++; // saltar '='
      while (i < len && /\s/.test(str[i])) i++;

      // Caso 1: Cadena entre comillas dobles o simples
      if (i < len && (str[i] === '"' || str[i] === "'")) {
        const quote = str[i];
        i++;
        let valor = '';
        while (i < len && str[i] !== quote) {
          if (str[i] === '\\' && i + 1 < len) {
            i++;
            valor += str[i];
          } else {
            valor += str[i];
          }
          i++;
        }
        if (i < len && str[i] === quote) {
          i++; // cerrar quote
        }
        params[clave] = valor;
      }
      // Caso 2: Llamada a sub-componente cta=button.primary("texto", href="#")
      else if (i < len && /[a-zA-Z0-9_.-]/.test(str[i])) {
        let valResto = '';
        let nivelParentesis = 0;
        while (i < len) {
          const ch = str[i];
          if (ch === '(') nivelParentesis++;
          if (ch === ')') nivelParentesis--;

          if (nivelParentesis === 0 && /\s/.test(ch)) {
            break;
          }
          valResto += ch;
          i++;
        }
        params[clave] = valResto;
      }
    } else {
      // Clave sin '=' (ej. flag o indicador)
      params[clave] = 'true';
    }
  }

  return params;
}

