/**
 * @fileoverview Catálogo estático de Style Packs propios de Castor.
 * Datos leídos y parseados directamente desde los archivos compactos .sp
 * bajo src/lib/estilos/sp/packs/, garantizando que el formato .sp sea la única
 * fuente de verdad.
 */

import { parseSp } from './sp/parser.js';
import { convertirSpAPackJson } from './sp/convertidor.js';

import castorMinimalSpTexto from './sp/packs/castor-minimal.sp?raw';
import castorAureaSpTexto from './sp/packs/castor-aurea.sp?raw';
import castorMonolitoSpTexto from './sp/packs/castor-monolito.sp?raw';

/**
 * @typedef {Object} StylePack
 * @property {string} id
 * @property {string} nombre
 * @property {string} autor
 * @property {'personal'|'comercial'|'agencia'} licencia
 * @property {number} precio_usd
 * @property {string} descripcion
 * @property {Object} tokens
 * @property {Object} reglas
 * @property {string} ejemplo
 */

const EJEMPLO_MINIMAL = `<div style="max-width: 1040px; margin: 0 auto; padding: 24px; background: #ffffff; color: #111827; border: 1px solid #e5e7eb; border-radius: 8px;">
  <h1 style="font-family: Inter, sans-serif; font-size: 24px; font-weight: 600; margin-bottom: 8px; color: #111827;">Diseño esencial</h1>
  <p style="color: #6b7280; font-size: 14px; margin-bottom: 16px;">Interfaces claras construidas con foco en el contenido y jerarquía calmada.</p>
  <button style="background: #18181b; color: #ffffff; padding: 8px 16px; border-radius: 6px; border: none; font-size: 14px; font-weight: 500;">Comenzar</button>
</div>`;

const EJEMPLO_AUREA = `<div style="max-width: 1280px; margin: 0 auto; padding: 48px 32px; background: #ede8df; color: #1c1917; border: 1px solid #d8d0c2; border-radius: 2px;">
  <span style="color: #b45309; font-size: 11px; text-transform: uppercase; letter-spacing: 0.12em; font-weight: 600;">Monografía · Edición II</span>
  <h1 style="font-family: Georgia, serif; font-size: 32px; font-weight: 400; letter-spacing: -0.02em; margin: 12px 0 16px; color: #1c1917;">Arquitectura Silenciosa</h1>
  <p style="color: #78716c; font-size: 16px; line-height: 1.6; max-width: 640px; margin-bottom: 32px; font-family: Georgia, serif;">Proyectos concebidos desde la materia noble, la sombra meditada y la quietud espacial.</p>
  <button style="background: #292524; color: #f6f3ee; padding: 12px 24px; border-radius: 2px; border: none; font-family: Georgia, serif; font-size: 14px;">Explorar obras</button>
</div>`;

const EJEMPLO_MONOLITO = `<div style="max-width: 1440px; margin: 0 auto; padding: 20px; background: #0f172a; color: #e2e8f0; border: 1px solid #1e293b; border-radius: 4px; font-family: 'JetBrains Mono', monospace;">
  <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 12px; font-size: 12px;">
    <span style="color: #06b6d4; font-weight: 600;">● NODO ACTIVO: agy-worker-01</span>
    <span style="color: #64748b;">LAT: 14ms · CARGA: 22%</span>
  </div>
  <h2 style="font-size: 18px; margin: 0 0 8px 0; color: #e2e8f0;">Consola de Supervisión</h2>
  <p style="color: #64748b; font-size: 13px; margin-bottom: 16px;">Supervisión continua de ejecuciones de agentes concurrentes.</p>
  <button style="background: #06b6d4; color: #090d16; font-weight: 600; padding: 6px 14px; border-radius: 4px; border: none; font-size: 12px; font-family: monospace;">Auditar ciclo</button>
</div>`;

export const CASTOR_MINIMAL = Object.freeze(
  convertirSpAPackJson(parseSp(castorMinimalSpTexto), EJEMPLO_MINIMAL)
);

export const CASTOR_AUREA = Object.freeze(
  convertirSpAPackJson(parseSp(castorAureaSpTexto), EJEMPLO_AUREA)
);

export const CASTOR_MONOLITO = Object.freeze(
  convertirSpAPackJson(parseSp(castorMonolitoSpTexto), EJEMPLO_MONOLITO)
);

export const STYLE_PACKS_CASTOR = Object.freeze([
  CASTOR_MINIMAL,
  CASTOR_AUREA,
  CASTOR_MONOLITO,
]);

export const STYLE_PACKS_POR_ID = Object.freeze({
  [CASTOR_MINIMAL.id]: CASTOR_MINIMAL,
  [CASTOR_AUREA.id]: CASTOR_AUREA,
  [CASTOR_MONOLITO.id]: CASTOR_MONOLITO,
});
