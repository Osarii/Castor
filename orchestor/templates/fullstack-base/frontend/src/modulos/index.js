// Registro de módulos del catálogo de Castor instalados en esta app.
// Cada módulo vive en src/modulos/<id>/modulo.jsx y exporta por defecto:
//   { id, rutas: [{ path, element }], navegacion?: { grupo, enlaces: [{ to, etiqueta, icono, roles? }] },
//     inicio?: Componente para el tablero de Inicio, activaSesion?: true }
// Vite los descubre solo: no hace falta editar App.jsx ni navegacion.js para agregar uno.
const encontrados = import.meta.glob('./*/modulo.jsx', { eager: true });

export const MODULOS = Object.keys(encontrados)
  .sort()
  .map((ruta) => encontrados[ruta].default)
  .filter(Boolean);

export const RUTAS_MODULOS = MODULOS.flatMap((m) => m.rutas || []);
export const NAVEGACION_MODULOS = MODULOS.filter((m) => m.navegacion).map((m) => m.navegacion);
export const INICIO_MODULOS = MODULOS.filter((m) => m.inicio).map((m) => ({ id: m.id, Componente: m.inicio }));
export const SESION_REQUERIDA = MODULOS.some((m) => m.activaSesion);
