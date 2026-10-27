// Genera docs/diagramas.md con el diagrama entidad-relación (desde las sentencias CREATE TABLE)
// y el diagrama de arquitectura, ambos en Mermaid (GitHub los dibuja solos).
//   node scripts/diagramas.mjs
// Lee backend/src/schema.sql y las tablas de lib/auth.js y lib/historial.js si la app las usa.
import { readFileSync, readdirSync, writeFileSync, mkdirSync, existsSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const raiz = join(dirname(fileURLToPath(import.meta.url)), '..');
const leer = (ruta) => (existsSync(join(raiz, ruta)) ? readFileSync(join(raiz, ruta), 'utf8') : '');

// Módulos del catálogo instalados (backend/src/modulos/<id>/index.js): sus CREATE TABLE también cuentan.
const carpetaModulos = join(raiz, 'backend/src/modulos');
const modulos = existsSync(carpetaModulos)
  ? readdirSync(carpetaModulos, { withFileTypes: true }).filter((d) => d.isDirectory()).map((d) => leer(`backend/src/modulos/${d.name}/index.js`)).sort()
  : [];
const usoApp = [leer('backend/src/app.js'), leer('backend/src/server.js'), ...modulos].join('\n');
const fuentes = [leer('backend/src/schema.sql'), ...modulos];
if (usoApp.includes('prepararAuth')) fuentes.push(leer('backend/src/lib/auth.js'));
if (usoApp.includes('prepararHistorial')) fuentes.push(leer('backend/src/lib/historial.js'));

export function tablasDesdeSql(sql) {
  const tablas = [];
  const patron = /CREATE TABLE(?: IF NOT EXISTS)?\s+(\w+)\s*\(([\s\S]*?)\);/gi;
  for (const [, nombre, cuerpo] of sql.matchAll(patron)) {
    const columnas = [];
    const relaciones = [];
    const partes = cuerpo.split(/,(?![^(]*\))/).map((p) => p.trim()).filter(Boolean);
    for (const parte of partes) {
      const fk = parte.match(/^FOREIGN KEY\s*\((\w+)\)\s*REFERENCES\s+(\w+)/i);
      if (fk) { relaciones.push({ columna: fk[1], destino: fk[2] }); continue; }
      if (/^(PRIMARY|UNIQUE|CHECK|CONSTRAINT)\b/i.test(parte)) continue;
      const [col, tipo = 'TEXT'] = parte.split(/\s+/);
      const ref = parte.match(/REFERENCES\s+(\w+)/i);
      const claves = [/PRIMARY KEY/i.test(parte) ? 'PK' : null, ref ? 'FK' : null, /UNIQUE/i.test(parte) ? 'UK' : null].filter(Boolean);
      columnas.push({ nombre: col, tipo: tipo.replace(/[^A-Za-z]/g, '').toUpperCase() || 'TEXT', claves });
      if (ref) relaciones.push({ columna: col, destino: ref[1] });
    }
    tablas.push({ nombre, columnas, relaciones });
  }
  return tablas;
}

export function mermaidER(tablas) {
  const lineas = ['erDiagram'];
  for (const t of tablas) {
    for (const r of t.relaciones) lineas.push(`  ${r.destino} ||--o{ ${t.nombre} : "${r.columna}"`);
  }
  for (const t of tablas) {
    lineas.push(`  ${t.nombre} {`);
    for (const c of t.columnas) lineas.push(`    ${c.tipo} ${c.nombre}${c.claves.length ? ` ${c.claves.join(',')}` : ''}`);
    lineas.push('  }');
  }
  return lineas.join('\n');
}

const tablas = fuentes.flatMap(tablasDesdeSql);
const arquitectura = `flowchart LR
  usuario([Persona usuaria]) --> spa[Frontend React + Vite<br/>páginas, componentes de layout]
  spa -- "fetch /api (JSON)" --> api[Backend Express<br/>rutas crearRecurso, auth, flujos]
  api --> lib[lib/: validar, errores, estados,<br/>agenda, reportes, alertas, csv]
  api --> db[(SQLite<br/>node:sqlite)]
  ci[GitHub Actions] -. pruebas y build .-> api
  docker[Docker: un contenedor<br/>sirve API y frontend] -. despliegue .-> api`;

const contenido = `# Diagramas

Generado con \`node scripts/diagramas.mjs\` a partir del esquema de la base de datos. No lo edites a mano.

## Modelo de datos (entidad-relación)

\`\`\`mermaid
${mermaidER(tablas)}
\`\`\`

## Arquitectura

\`\`\`mermaid
${arquitectura}
\`\`\`
`;

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  mkdirSync(join(raiz, 'docs'), { recursive: true });
  writeFileSync(join(raiz, 'docs/diagramas.md'), contenido);
  console.log(`docs/diagramas.md: ${tablas.length} tablas`);
}
