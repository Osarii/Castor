// Bloque de instrucciones para el agente cuando se usa una plantilla zip.
// El agente no escribe HTML: solo devuelve un JSON {campo: "texto"}; el HTML sale de la plantilla.

import { esquemaParaAgente } from './plantilla.js';

/**
 * @param {{ nombre: string, campos: Record<string, {descripcion: string, max: number}> }} manifiesto
 * @param {string} [bloqueEstilo] directiva visual del Style Pack activo (opcional)
 * @returns {string}
 */
export function generarPromptPlantilla(manifiesto, bloqueEstilo = '') {
  if (!manifiesto || typeof manifiesto.nombre !== 'string' || !manifiesto.campos) {
    throw new Error('El manifiesto de la plantilla no es válido.');
  }
  const partes = [
    `[PLANTILLA: ${manifiesto.nombre.toUpperCase()}]`,
    'No escribas HTML ni CSS. La estructura y el estilo ya están definidos por la plantilla.',
    'Responde SOLO con un objeto JSON, sin texto adicional ni bloques de código, con exactamente estas claves.',
    'Todos los valores son texto plano (sin etiquetas HTML) y respetan el máximo de caracteres indicado:',
    esquemaParaAgente(manifiesto),
  ];
  if (bloqueEstilo) partes.push(bloqueEstilo);
  return partes.join('\n');
}
