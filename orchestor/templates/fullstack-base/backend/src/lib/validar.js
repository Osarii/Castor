import { crearError } from './errores.js';

// Validación declarativa de la entrada de la API.
// esquema: { campo: { tipo, requerido?, min?, max?, opciones?, etiqueta?, defecto? } }
//   tipo: 'texto' | 'entero' | 'numero' | 'booleano' | 'fecha' | 'fechahora' | 'correo' | 'opcion' | 'id'
//   - fechahora: 'AAAA-MM-DDTHH:MM' (hora local, como la da <input type="datetime-local">).
//   - texto: se recorta; min/max cuentan caracteres.
//   - entero/numero: min/max son el rango permitido. 'id' es un entero > 0 (para relaciones).
//   - fecha: 'AAAA-MM-DD'. correo: formato básico. opcion: uno de `opciones`.
// parcial = true (para PUT/PATCH) valida solo los campos presentes.
// Devuelve un objeto limpio; si algo falla lanza 400 con { campos: { campo: mensaje } }.
const CORREO = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;
const FECHA = /^\d{4}-\d{2}-\d{2}$/;
const FECHA_HORA = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}(:\d{2})?$/;

function validarCampo(valor, regla, etiqueta) {
  switch (regla.tipo) {
    case 'texto':
    case 'correo': {
      if (typeof valor !== 'string') return [null, `${etiqueta} debe ser texto`];
      const limpio = valor.trim();
      if (regla.requerido && limpio === '') return [null, `${etiqueta} es obligatorio`];
      if (regla.min !== undefined && limpio.length < regla.min) return [null, `${etiqueta} debe tener al menos ${regla.min} caracteres`];
      if (regla.max !== undefined && limpio.length > regla.max) return [null, `${etiqueta} admite como máximo ${regla.max} caracteres`];
      if (regla.tipo === 'correo' && limpio !== '' && !CORREO.test(limpio)) return [null, `${etiqueta} no es un correo válido`];
      return [limpio === '' ? null : limpio, null];
    }
    case 'entero':
    case 'id':
    case 'numero': {
      const numero = typeof valor === 'string' && valor.trim() !== '' ? Number(valor) : valor;
      if (typeof numero !== 'number' || !Number.isFinite(numero)) return [null, `${etiqueta} debe ser un número`];
      if ((regla.tipo === 'entero' || regla.tipo === 'id') && !Number.isInteger(numero)) return [null, `${etiqueta} debe ser un número entero`];
      if (regla.tipo === 'id' && numero <= 0) return [null, `Selecciona ${etiqueta.toLowerCase()}`];
      if (regla.min !== undefined && numero < regla.min) return [null, `${etiqueta} debe ser mayor o igual a ${regla.min}`];
      if (regla.max !== undefined && numero > regla.max) return [null, `${etiqueta} debe ser menor o igual a ${regla.max}`];
      return [numero, null];
    }
    case 'booleano':
      if (typeof valor !== 'boolean') return [null, `${etiqueta} debe ser verdadero o falso`];
      return [valor ? 1 : 0, null];
    case 'fecha':
      if (typeof valor !== 'string' || !FECHA.test(valor) || Number.isNaN(Date.parse(valor))) return [null, `${etiqueta} debe ser una fecha válida`];
      return [valor, null];
    case 'fechahora':
      if (typeof valor !== 'string' || !FECHA_HORA.test(valor) || Number.isNaN(Date.parse(valor))) return [null, `${etiqueta} debe ser una fecha y hora válidas`];
      return [valor.slice(0, 16), null];
    case 'opcion':
      if (!regla.opciones?.includes(valor)) return [null, `${etiqueta} debe ser una de: ${regla.opciones?.join(', ')}`];
      return [valor, null];
    default:
      throw new Error(`Tipo de validación desconocido: ${regla.tipo}`);
  }
}

export function validar(datos, esquema, { parcial = false } = {}) {
  if (!datos || typeof datos !== 'object' || Array.isArray(datos)) {
    throw crearError(400, 'Se esperaba un objeto JSON con los datos');
  }
  const limpio = {};
  const campos = {};
  for (const [campo, regla] of Object.entries(esquema)) {
    const etiqueta = regla.etiqueta || campo;
    const presente = Object.prototype.hasOwnProperty.call(datos, campo) && datos[campo] !== undefined && datos[campo] !== null && datos[campo] !== '';
    if (!presente) {
      if (parcial) continue;
      if (regla.requerido) {
        campos[campo] = regla.tipo === 'id' ? `Selecciona ${etiqueta.toLowerCase()}` : `${etiqueta} es obligatorio`;
      } else if (regla.defecto !== undefined) {
        limpio[campo] = regla.defecto;
      } else {
        limpio[campo] = null;
      }
      continue;
    }
    const [valor, error] = validarCampo(datos[campo], regla, etiqueta);
    if (error) campos[campo] = error;
    else limpio[campo] = valor;
  }
  if (Object.keys(campos).length > 0) {
    throw crearError(400, 'Revisa los datos del formulario', campos);
  }
  return limpio;
}
