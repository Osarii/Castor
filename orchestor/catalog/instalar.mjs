#!/usr/bin/env node
// Instala módulos del catálogo de Castor en un proyecto creado con templates/fullstack-base.
//   node catalog/instalar.mjs <carpeta-del-proyecto> <id> [<id> …]
//   node catalog/instalar.mjs --lista            muestra el catálogo
// Resuelve dependencias, copia catalog/modulos/<id>/archivos/ al proyecto sin sobrescribir nada
// y registra lo instalado en castor.modulos.json (id, versión y SHA-256 de cada archivo).
// La instalación es solo copia de archivos: el backend y el frontend descubren los módulos solos.
import { createHash } from 'node:crypto';
import { existsSync, lstatSync, mkdirSync, readdirSync, readFileSync, realpathSync, statSync, writeFileSync } from 'node:fs';
import { dirname, join, relative, resolve, sep } from 'node:path';
import { fileURLToPath } from 'node:url';

const CATALOGO = join(dirname(fileURLToPath(import.meta.url)), 'modulos');
const ID = /^[a-z][a-z0-9-]{1,40}$/;

export function leerCatalogo(carpeta = CATALOGO) {
  return readdirSync(carpeta, { withFileTypes: true })
    .filter((d) => d.isDirectory() && existsSync(join(carpeta, d.name, 'modulo.json')))
    .map((d) => {
      const ficha = JSON.parse(readFileSync(join(carpeta, d.name, 'modulo.json'), 'utf8'));
      if (ficha.schema !== 'castor.modulo/v1' || ficha.id !== d.name || !ID.test(ficha.id)) {
        throw new Error(`Ficha inválida en catalog/modulos/${d.name}/modulo.json`);
      }
      return { ...ficha, carpeta: join(carpeta, d.name) };
    })
    .sort((a, b) => a.id.localeCompare(b.id));
}

function archivosDe(carpeta, base = carpeta) {
  return readdirSync(carpeta).flatMap((nombre) => {
    const ruta = join(carpeta, nombre);
    return statSync(ruta).isDirectory() ? archivosDe(ruta, base) : [relative(base, ruta).split(sep).join('/')];
  });
}

export function resolverDependencias(catalogo, ids) {
  const porId = new Map(catalogo.map((m) => [m.id, m]));
  const orden = [];
  const visitar = (id, cadena) => {
    const m = porId.get(id);
    if (!m) throw new Error(`El módulo «${id}» no existe en el catálogo`);
    if (cadena.includes(id)) throw new Error(`Dependencia circular: ${[...cadena, id].join(' → ')}`);
    for (const dep of m.dependencias || []) visitar(dep, [...cadena, id]);
    if (!orden.includes(m)) orden.push(m);
  };
  ids.forEach((id) => visitar(id, []));
  return orden;
}

/** Shared copy-only installer used by the CLI and the engine's commit-pinned catalog snapshot. */
export function copiarArchivos(destino, archivos) {
  const root = realpathSync(destino);
  const files = archivos.map(file => ({ ...file, target: resolve(root, file.path) }));
  for (const file of files) {
    const rel = relative(root, file.target);
    if (!rel || rel.startsWith(`..${sep}`) || rel === '..' || existsSync(file.target)) throw new Error(`No se instala: ${file.path} ya existe o sale del proyecto`);
    for (let parent = dirname(file.target); parent !== root; parent = dirname(parent)) {
      if (parent === dirname(parent)) throw new Error('Destino fuera del proyecto');
      if (existsSync(parent) && (!lstatSync(parent).isDirectory() || lstatSync(parent).isSymbolicLink())) throw new Error(`No se instala: ruta no segura ${relative(root, parent)}`);
    }
  }
  for (const file of files) {
    const parents = [];
    for (let parent = dirname(file.target); parent !== root; parent = dirname(parent)) parents.push(parent);
    for (const parent of parents.reverse()) if (!existsSync(parent)) mkdirSync(parent, { mode: 0o755 });
    writeFileSync(file.target, file.content, { flag: 'wx', mode: 0o644 });
  }
}

export function instalar(proyecto, ids, { catalogo = leerCatalogo() } = {}) {
  const destino = resolve(proyecto);
  if (!existsSync(join(destino, 'backend/src/modulos.js')) || !existsSync(join(destino, 'frontend/src/modulos/index.js'))) {
    throw new Error('El proyecto no tiene el registro de módulos de la plantilla (backend/src/modulos.js y frontend/src/modulos/index.js)');
  }
  const registroRuta = join(destino, 'castor.modulos.json');
  const registro = existsSync(registroRuta) ? JSON.parse(readFileSync(registroRuta, 'utf8')) : { schema: 'castor.modulos/v1', modulos: [] };
  const instalados = new Set(registro.modulos.map((m) => m.id));
  const plan = resolverDependencias(catalogo, ids).filter((m) => !instalados.has(m.id));

  const copies = plan.flatMap(m => archivosDe(join(m.carpeta, 'archivos')).map(path => ({ path, content: readFileSync(join(m.carpeta, 'archivos', path)) })));
  // Preflight and copy is shared with the engine so no caller can overwrite a project file.
  copiarArchivos(destino, copies);
  for (const m of plan) {
    const origen = join(m.carpeta, 'archivos');
    const archivos = archivosDe(origen);
    registro.modulos.push({
      id: m.id,
      version: m.version,
      archivos: Object.fromEntries(archivos.map((a) => [a, createHash('sha256').update(readFileSync(join(destino, a))).digest('hex')])),
    });
  }
  writeFileSync(registroRuta, `${JSON.stringify(registro, null, 2)}\n`);
  return plan.map((m) => m.id);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [proyecto, ...ids] = process.argv.slice(2);
  if (proyecto === '--lista') {
    for (const m of leerCatalogo()) console.log(`${m.id.padEnd(12)} ${m.version.padEnd(7)} ${m.titulo}${m.dependencias.length ? `  (requiere ${m.dependencias.join(', ')})` : ''}`);
  } else if (!proyecto || ids.length === 0) {
    console.error('Uso: node catalog/instalar.mjs <carpeta-del-proyecto> <id> [<id> …]   ·   --lista');
    process.exit(2);
  } else {
    try {
      const hechos = instalar(proyecto, ids);
      console.log(hechos.length ? `Instalados: ${hechos.join(', ')}` : 'Nada que instalar: ya estaban instalados');
    } catch (err) {
      console.error(err.message);
      process.exit(1);
    }
  }
}
