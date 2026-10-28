import { test, describe } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { validarSpec } from './spec-formato.js';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const appRoot = path.resolve(__dirname, '..', '..');

describe('SPEC.md de la aplicación y módulos instalados', () => {
  test('backend/SPEC.md existe y es válido', () => {
    const specPath = path.join(appRoot, 'backend', 'SPEC.md');
    assert.ok(fs.existsSync(specPath), 'backend/SPEC.md debe existir');
    const contenido = fs.readFileSync(specPath, 'utf8');
    const res = validarSpec(contenido, { area: 'app' });
    assert.equal(res.ok, true, `backend/SPEC.md tiene errores: ${JSON.stringify(res.errores)}`);
    assert.ok(res.secciones, 'Debe parsear las secciones de backend/SPEC.md');
  });

  test('cada módulo instalado con index.js tiene SPEC.md válido con # <id>', () => {
    const modulosDir = path.join(appRoot, 'backend', 'src', 'modulos');
    if (!fs.existsSync(modulosDir)) return;

    const entradas = fs.readdirSync(modulosDir, { withFileTypes: true });
    for (const ent of entradas) {
      if (!ent.isDirectory()) continue;
      const id = ent.name;
      const indexJs = path.join(modulosDir, id, 'index.js');
      if (!fs.existsSync(indexJs)) continue;

      const specPath = path.join(modulosDir, id, 'SPEC.md');
      assert.ok(fs.existsSync(specPath), `El módulo ${id} debe tener ${specPath}`);
      const contenido = fs.readFileSync(specPath, 'utf8');
      const res = validarSpec(contenido, { area: id });
      assert.equal(res.ok, true, `SPEC.md del módulo ${id} tiene errores: ${JSON.stringify(res.errores)}`);
    }
  });

  test('cada archivo de prueba listado en ## Pruebas existe desde la raíz de la app', () => {
    const specsAVerificar = [];

    const appSpecPath = path.join(appRoot, 'backend', 'SPEC.md');
    if (fs.existsSync(appSpecPath)) {
      specsAVerificar.push({ ruta: 'backend/SPEC.md', contenido: fs.readFileSync(appSpecPath, 'utf8'), area: 'app' });
    }

    const modulosDir = path.join(appRoot, 'backend', 'src', 'modulos');
    if (fs.existsSync(modulosDir)) {
      const entradas = fs.readdirSync(modulosDir, { withFileTypes: true });
      for (const ent of entradas) {
        if (!ent.isDirectory()) continue;
        const id = ent.name;
        const indexJs = path.join(modulosDir, id, 'index.js');
        const specPath = path.join(modulosDir, id, 'SPEC.md');
        if (fs.existsSync(indexJs) && fs.existsSync(specPath)) {
          specsAVerificar.push({ ruta: `backend/src/modulos/${id}/SPEC.md`, contenido: fs.readFileSync(specPath, 'utf8'), area: id });
        }
      }
    }

    for (const spec of specsAVerificar) {
      const res = validarSpec(spec.contenido, { area: spec.area });
      assert.equal(res.ok, true, `${spec.ruta} debe ser válido`);
      for (const prueba of res.secciones.pruebas) {
        const rutaCompleta = path.join(appRoot, prueba.ruta);
        assert.ok(
          fs.existsSync(rutaCompleta),
          `El archivo de prueba "${prueba.ruta}" declarado en ${spec.ruta} debe existir en el disco`
        );
      }
    }
  });

  describe('Casos del validador con textos en línea', () => {
    const BASE_VALIDA = `# app

## Qué hace
Descripción válida de la aplicación dentro de los límites de caracteres permitidos.

## Endpoints
- GET /api/health — Comprobación de estado del servicio

## Tablas
- categorias — Categorías de productos

## Páginas
- / — Página de inicio

## Roles
- ninguno

## Dependencias
- ninguno

## Puntos de ajuste
- Configuración en navegacion.js

## Pruebas
- backend/tests/app.test.js — Pruebas de app
`;

    test('caso válido pasa sin errores', () => {
      const res = validarSpec(BASE_VALIDA, { area: 'app' });
      assert.equal(res.ok, true);
      assert.equal(res.errores.length, 0);
      assert.ok(res.secciones);
    });

    test('TAMANO: detecta exceso de tamaño y reporta línea', () => {
      const textoLargo = BASE_VALIDA + '\n' + 'A'.repeat(4100);
      const res = validarSpec(textoLargo, { area: 'app' });
      assert.equal(res.ok, false);
      const err = res.errores.find((e) => e.codigo === 'TAMANO');
      assert.ok(err, 'Debe reportar error TAMANO');
      assert.equal(err.linea, 1);
    });

    test('ENCABEZADO: detecta encabezado incorrecto y reporta línea 1', () => {
      const textoEnc = BASE_VALIDA.replace(/^# app/, 'Encabezado sin formato');
      const res = validarSpec(textoEnc, { area: 'app' });
      assert.equal(res.ok, false);
      const err = res.errores.find((e) => e.codigo === 'ENCABEZADO');
      assert.ok(err, 'Debe reportar error ENCABEZADO');
      assert.equal(err.linea, 1);
    });

    test('SECCION_FALTA: detecta omisión de sección obligatoria', () => {
      const textoFalta = BASE_VALIDA.replace(/## Pruebas[\s\S]*$/, '');
      const res = validarSpec(textoFalta, { area: 'app' });
      assert.equal(res.ok, false);
      const err = res.errores.find((e) => e.codigo === 'SECCION_FALTA');
      assert.ok(err, 'Debe reportar error SECCION_FALTA');
    });

    test('SECCION_ORDEN: detecta sección fuera del orden prescrito y reporta línea', () => {
      const textoOrden = `# app

## Endpoints
- GET /api/health — Comprobación de estado del servicio

## Qué hace
Descripción válida.

## Tablas
- categorias — Categorías

## Páginas
- / — Inicio

## Roles
- ninguno

## Dependencias
- ninguno

## Puntos de ajuste
- Config

## Pruebas
- backend/tests/app.test.js — Test
`;
      const res = validarSpec(textoOrden, { area: 'app' });
      assert.equal(res.ok, false);
      const err = res.errores.find((e) => e.codigo === 'SECCION_ORDEN');
      assert.ok(err, 'Debe reportar error SECCION_ORDEN');
      assert.equal(err.linea, 3);
    });

    test('SECCION_DESCONOCIDA: detecta sección no permitida y reporta línea', () => {
      const textoDesc = `# app

## SeccionInexistente
- algo

## Qué hace
Descripción válida.

## Endpoints
- GET /api/health — Health

## Tablas
- categorias — Categorías

## Páginas
- / — Inicio

## Roles
- ninguno

## Dependencias
- ninguno

## Puntos de ajuste
- Config

## Pruebas
- backend/tests/app.test.js — Test
`;
      const res = validarSpec(textoDesc, { area: 'app' });
      assert.equal(res.ok, false);
      const err = res.errores.find((e) => e.codigo === 'SECCION_DESCONOCIDA');
      assert.ok(err, 'Debe reportar error SECCION_DESCONOCIDA');
      assert.equal(err.linea, 3);
    });

    test('LINEA: detecta bloques de código y reporta número de línea', () => {
      const textoLinea = BASE_VALIDA.replace('## Qué hace', '## Qué hace\n```js\nconsole.log(1);\n```');
      const res = validarSpec(textoLinea, { area: 'app' });
      assert.equal(res.ok, false);
      const err = res.errores.find((e) => e.codigo === 'LINEA');
      assert.ok(err, 'Debe reportar error LINEA');
      assert.equal(err.linea, 4);
    });

    test('SECCION_VACIA: detecta sección sin contenido y reporta línea', () => {
      const textoVacia = `# app

## Qué hace
Descripción válida.

## Endpoints

## Tablas
- categorias — Categorías

## Páginas
- / — Inicio

## Roles
- ninguno

## Dependencias
- ninguno

## Puntos de ajuste
- Config

## Pruebas
- backend/tests/app.test.js — Test
`;
      const res = validarSpec(textoVacia, { area: 'app' });
      assert.equal(res.ok, false);
      const err = res.errores.find((e) => e.codigo === 'SECCION_VACIA');
      assert.ok(err, 'Debe reportar error SECCION_VACIA');
      assert.equal(err.linea, 6);
    });

    test('CONTROL: detecta caracteres de control y reporta línea', () => {
      const textoCtrl = BASE_VALIDA.replace('## Qué hace', '## Qué hace\x00');
      const res = validarSpec(textoCtrl, { area: 'app' });
      assert.equal(res.ok, false);
      const err = res.errores.find((e) => e.codigo === 'CONTROL');
      assert.ok(err, 'Debe reportar error CONTROL');
      assert.equal(err.linea, 3);
    });

    test('DELIMITADOR: detecta texto CASTOR_ reservado y reporta línea', () => {
      const textoDelim = BASE_VALIDA.replace('## Qué hace', '## Qué hace CASTOR_BLOQUE');
      const res = validarSpec(textoDelim, { area: 'app' });
      assert.equal(res.ok, false);
      const err = res.errores.find((e) => e.codigo === 'DELIMITADOR');
      assert.ok(err, 'Debe reportar error DELIMITADOR');
      assert.equal(err.linea, 3);
    });
  });
});
