#!/usr/bin/env node
// Instala módulos del catálogo de Castor en un proyecto creado con templates/fullstack-base.
//   node catalog/instalar.mjs <carpeta-del-proyecto> <id> [<id> …]
//   node catalog/instalar.mjs --lista            muestra el catálogo
// Resuelve dependencias, copia catalog/modulos/<id>/archivos/ al proyecto sin sobrescribir nada
// y registra lo instalado en castor.modulos.json (id, versión y SHA-256 de cada archivo).
// La instalación es solo copia de archivos: el backend y el frontend descubren los módulos solos.
import { createHash } from 'node:crypto';
import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from 'node:fs';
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

export function instalar(proyecto, ids, { catalogo = leerCatalogo() } = {}) {
  const destino = resolve(proyecto);
  if (!existsSync(join(destino, 'backend/src/modulos.js')) || !existsSync(join(destino, 'frontend/src/modulos/index.js'))) {
    throw new Error('El proyecto no tiene el registro de módulos de la plantilla (backend/src/modulos.js y frontend/src/modulos/index.js)');
  }
  const registroRuta = join(destino, 'castor.modulos.json');
  const registro = existsSync(registroRuta) ? JSON.parse(readFileSync(registroRuta, 'utf8')) : { schema: 'castor.modulos/v1', modulos: [] };
  const instalados = new Set(registro.modulos.map((m) => m.id));
  const plan = resolverDependencias(catalogo, ids).filter((m) => !instalados.has(m.id));

  // Comprueba todo antes de copiar: ningún archivo puede existir ya en el proyecto.
  for (const m of plan) {
    for (const archivo of archivosDe(join(m.carpeta, 'archivos'))) {
      if (existsSync(join(destino, archivo))) throw new Error(`No se instala ${m.id}: ${archivo} ya existe en el proyecto`);
    }
  }
  for (const m of plan) {
    const origen = join(m.carpeta, 'archivos');
    const archivos = archivosDe(origen);
    for (const archivo of archivos) {
      mkdirSync(dirname(join(destino, archivo)), { recursive: true });
      cpSync(join(origen, archivo), join(destino, archivo));
    }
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
