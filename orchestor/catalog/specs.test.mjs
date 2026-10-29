import { test, describe } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { validarSpec, normalizarRutaFicha } from '../templates/fullstack-base/backend/tests/spec-formato.js';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const modulosDir = path.join(__dirname, 'modulos');
const baseLib = path.join(__dirname, '..', 'templates', 'fullstack-base', 'backend', 'src', 'lib');
const libFiles = fs.existsSync(baseLib)
  ? fs.readdirSync(baseLib).map((f) => fs.readFileSync(path.join(baseLib, f), 'utf8')).join('\n')
  : '';

const EXCLUIDOS = new Set([
  'GET', 'POST', 'PUT', 'PATCH', 'DELETE', 'CRUD',
  'HTTP', 'HTTPS', 'JSON', 'HTML', 'REST', 'SQL',
  'UUID', 'URL', 'URI', 'CSV', 'PDF', 'SLA', 'IVA'
]);

describe('SPEC.md de módulos del catálogo', () => {
  const modulos = fs
    .readdirSync(modulosDir, { withFileTypes: true })
    .filter((ent) => ent.isDirectory())
    .map((ent) => ent.name);

  for (const id of modulos) {
    const modDir = path.join(modulosDir, id);
    const jsonPath = path.join(modDir, 'modulo.json');
    if (!fs.existsSync(jsonPath)) continue;

    describe(`Módulo: ${id}`, () => {
      const json = JSON.parse(fs.readFileSync(jsonPath, 'utf8'));
      const specPath = path.join(modDir, 'archivos', 'backend', 'src', 'modulos', id, 'SPEC.md');

      test('SPEC.md existe y es válido con # <id>', () => {
        assert.ok(fs.existsSync(specPath), `SPEC.md debe existir en ${specPath}`);
        const contenido = fs.readFileSync(specPath, 'utf8');
        const res = validarSpec(contenido, { area: id });
        assert.equal(res.ok, true, `Errores en ${specPath}: ${JSON.stringify(res.errores)}`);
      });

      test('Endpoints, Tablas, Páginas, Roles y Dependencias coinciden con modulo.json', () => {
        const contenido = fs.readFileSync(specPath, 'utf8');
        const res = validarSpec(contenido, { area: id });
        assert.equal(res.ok, true);

        // Endpoints
        const fichaEndpoints = json.rutas_api.map((r) => {
          const n = normalizarRutaFicha(r);
          return `${n.metodos} ${n.ruta}`;
        });
        const specEndpoints = res.secciones.endpoints.map((e) => `${e.metodos} ${e.ruta}`);
        assert.deepEqual(specEndpoints, fichaEndpoints, 'Endpoints deben coincidir exactamente con modulo.json');

        // Tablas
        const specTablas = res.secciones.tablas.map((t) => t.tabla);
        assert.deepEqual(specTablas, json.tablas, 'Tablas deben coincidir con modulo.json');

        // Páginas
        const specPaginas = res.secciones.paginas.map((p) => p.ruta);
        assert.deepEqual(specPaginas, json.paginas, 'Páginas deben coincidir con modulo.json');

        // Roles
        const specRoles = res.secciones.roles.map((r) => r.rol);
        assert.deepEqual(specRoles, json.roles, 'Roles deben coincidir con modulo.json');

        // Dependencias
        assert.deepEqual(res.secciones.dependencias, json.dependencias, 'Dependencias deben coincidir con modulo.json');
      });

      test('archivos declarados en ## Pruebas existen dentro de archivos/', () => {
        const contenido = fs.readFileSync(specPath, 'utf8');
        const res = validarSpec(contenido, { area: id });
        assert.equal(res.ok, true);

        for (const prueba of res.secciones.pruebas) {
          const rutaCompleta = path.join(modDir, 'archivos', prueba.ruta);
          assert.ok(
            fs.existsSync(rutaCompleta),
            `El archivo de prueba "${prueba.ruta}" declarado en ${specPath} no existe en archivos/`
          );
        }
      });

      test('literales de prefijo de endpoints, tablas y páginas aparecen en el código del módulo', () => {
        const contenido = fs.readFileSync(specPath, 'utf8');
        const res = validarSpec(contenido, { area: id });
        assert.equal(res.ok, true);

        const indexJsPath = path.join(modDir, 'archivos', 'backend', 'src', 'modulos', id, 'index.js');
        const indexJs = fs.readFileSync(indexJsPath, 'utf8');

        // Prefijos estáticos de endpoints
        for (const ep of res.secciones.endpoints) {
          const prefijo = ep.ruta.split('/:')[0];
          assert.ok(
            indexJs.includes(prefijo),
            `El prefijo "${prefijo}" del endpoint ${ep.ruta} debe aparecer como literal en ${indexJsPath}`
          );
        }

        // CREATE TABLE en index.js o en backend/src/lib/
        for (const t of res.secciones.tablas) {
          const re = new RegExp('CREATE TABLE.*' + t.tabla, 'i');
          const encontrada = re.test(indexJs) || re.test(libFiles);
          assert.ok(
            encontrada,
            `La tabla "${t.tabla}" debe tener CREATE TABLE en index.js o en backend/src/lib/`
          );
        }

        // Páginas como literal en modulo.jsx
        const modJsxPath = path.join(modDir, 'archivos', 'frontend', 'src', 'modulos', id, 'modulo.jsx');
        const modJsx = fs.readFileSync(modJsxPath, 'utf8');
        for (const p of res.secciones.paginas) {
          assert.ok(
            modJsx.includes(p.ruta),
            `La página "${p.ruta}" debe aparecer como literal en ${modJsxPath}`
          );
        }
      });

      test('identificadores en mayúsculas y nombres flujo... de ## Puntos de ajuste existen en el código', () => {
        const contenido = fs.readFileSync(specPath, 'utf8');
        const res = validarSpec(contenido, { area: id });
        assert.equal(res.ok, true);

        const indexJsPath = path.join(modDir, 'archivos', 'backend', 'src', 'modulos', id, 'index.js');
        const modJsxPath = path.join(modDir, 'archivos', 'frontend', 'src', 'modulos', id, 'modulo.jsx');
        const indexJs = fs.readFileSync(indexJsPath, 'utf8');
        const modJsx = fs.readFileSync(modJsxPath, 'utf8');
        const codigo = indexJs + '\n' + modJsx;

        for (const punto of res.secciones.puntos_de_ajuste) {
          const mayusculas = (punto.match(/[A-Z][A-Z0-9_]{3,}/g) || []).filter((t) => !EXCLUIDOS.has(t));
          const flujos = punto.match(/\bflujo[a-zA-Z0-9_]+\b/g) || [];
          const tokens = [...new Set([...mayusculas, ...flujos])];
          for (const token of tokens) {
            assert.ok(
              codigo.includes(token),
              `El identificador "${token}" de ## Puntos de ajuste no existe en index.js ni en modulo.jsx de ${id}`
            );
          }
        }
      });
    });
  }
});
