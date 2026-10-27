import { readdirSync, existsSync } from 'node:fs';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { join } from 'node:path';

// Registro de módulos del catálogo de Castor (orchestor/catalog/modulos).
// Cada módulo instalado vive en backend/src/modulos/<id>/index.js y exporta por defecto:
//   { id, dependencias: ['auth'], esquema: 'CREATE TABLE …', datos: 'INSERT …', montar(app, db) }
// No hace falta editar app.js ni server.js para agregar un módulo: se descubren solos.
const CARPETA = fileURLToPath(new URL('./modulos/', import.meta.url));

export async function cargarModulos(carpeta = CARPETA) {
  if (!existsSync(carpeta)) return [];
  const ids = readdirSync(carpeta, { withFileTypes: true })
    .filter((d) => d.isDirectory() && existsSync(join(carpeta, d.name, 'index.js')))
    .map((d) => d.name)
    .sort();
  const modulos = [];
  for (const id of ids) {
    const { default: modulo } = await import(pathToFileURL(join(carpeta, id, 'index.js')).href);
    if (!modulo || modulo.id !== id) throw new Error(`El módulo ${id} debe exportar por defecto { id: '${id}', … }`);
    modulos.push(modulo);
  }
  return ordenarPorDependencias(modulos);
}

export function ordenarPorDependencias(modulos) {
  const porId = new Map(modulos.map((m) => [m.id, m]));
  const orden = [];
  const visitando = new Set();
  const visitar = (m, cadena = []) => {
    if (orden.includes(m)) return;
    if (visitando.has(m.id)) throw new Error(`Dependencia circular: ${[...cadena, m.id].join(' → ')}`);
    visitando.add(m.id);
    for (const dep of m.dependencias || []) {
      const requerido = porId.get(dep);
      if (!requerido) throw new Error(`El módulo ${m.id} necesita el módulo ${dep}, que no está instalado`);
      visitar(requerido, [...cadena, m.id]);
    }
    visitando.delete(m.id);
    orden.push(m);
  };
  modulos.forEach((m) => visitar(m));
  return orden;
}

// Crea las tablas de cada módulo y, si se pide, carga sus datos de ejemplo.
export function prepararModulos(db, modulos, { conDatos = false } = {}) {
  for (const m of modulos) {
    if (m.esquema) db.exec(m.esquema);
    m.preparar?.(db);
  }
  if (conDatos) {
    for (const m of modulos) {
      if (m.datos) db.exec(m.datos);
      m.sembrar?.(db);
    }
  }
}
