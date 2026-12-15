import { expect, test } from 'bun:test';
import { parse } from 'svelte/compiler';
import ts from 'typescript';
import { fileURLToPath } from 'node:url';
import { resolve, dirname } from 'node:path';

const raiz = fileURLToPath(new URL('../../', import.meta.url));
const excepcionesCss: Record<string, readonly string[]> = {
  'app.css': ['@keyframes gira', 'gira 1s linear infinite'],
  'lib/ui/base.css': ['@keyframes brillo', 'brillo 1.4s ease-in-out infinite'],
  'lib/shell/IconoEstado.svelte': ['gira 1.1s linear infinite', 'none'],
  'lib/ui/botones/BotonNuevo.svelte': ['@keyframes gira', 'gira .7s linear infinite', 'none'],
  'lib/ui/Actualizacion.svelte': ['@keyframes pulso', 'pulso 1.5s ease-in-out infinite'],
  'lib/ui/TrazaAgente.svelte': ['@keyframes pulso', 'pulso 1.5s ease-in-out infinite alternate', 'none'],
  'lib/ui/Grabador.svelte': ['@keyframes pulso-rec', 'pulso-rec 1.4s ease-out infinite', 'none'],
  'lib/modulos/design/design-mode.css': ['@keyframes browser-pulse', 'browser-pulse 1s ease-in-out infinite alternate', 'none'],
  'lib/ui/accesibilidad.css': ['none !important', 'paused !important'],
};
const cuadrosPermitidos: Record<string, number> = {
  'lib/ui/movimiento/cifra.ts': 1,
  'lib/ui/movimiento/cuadro.ts': 1,
  'lib/ui/movimiento/medidorCuadros.ts': 1,
  'lib/modulos/internet/geometria.ts': 1,
  'lib/modulos/terminal/sesion.ts': 1,
  'movil/vistas/EscanearQrMovil.svelte': 2,
};

function visitar(valor: unknown, fn: (nodo: Record<string, any>) => void) {
  if (!valor || typeof valor !== 'object') return;
  if (Array.isArray(valor)) { valor.forEach(hijo => visitar(hijo, fn)); return; }
  const nodo = valor as Record<string, any>;
  fn(nodo);
  for (const [clave, hijo] of Object.entries(nodo)) {
    if (!['metadata', 'parent'].includes(clave)) visitar(hijo, fn);
  }
}

const motor = 'lib/ui/movimiento/motor.ts';
const adaptadores = new Set(['entrada', 'salida', 'alternarMovimiento']);
const accionesMotor = new Set(['momento', 'relleno', 'progreso', 'contar', 'entradaLateral', 'desplegarAcordeon', 'aparecer', 'girarIndicador']);
const lienzosDelMotor = ['lib/ui/orbe/Orbe.svelte', 'lib/ui/voz/DictadoMonticulo.svelte'];
const estiloSuelto = /(?:^|[;{])\s*(?:-webkit-)?(?:animation|transition)(?:-[\w-]+)?\s*:/im;

test('el movimiento de interfaz pasa por el motor y los indicadores conservan su inventario', async () => {
  const inventario = await Bun.file(new URL('../../../docs/inventario-animaciones.md', import.meta.url)).text();
  const conservadas = inventario.split('\n').filter(linea => linea.includes('conservada:'));
  const faltas: string[] = [];
  for (const archivo of [...Object.keys(excepcionesCss), ...Object.keys(cuadrosPermitidos)]) {
    expect(conservadas.some(linea => linea.includes(`src/${archivo}:`)), archivo).toBe(true);
  }
  for (const archivo of lienzosDelMotor) {
    expect(conservadas.some(linea => linea.includes(`src/${archivo}:`)), archivo).toBe(true);
    const fuente = await Bun.file(`${raiz}/${archivo}`).text();
    expect(fuente).toContain("from '$lib/ui/movimiento/lienzoVisible'");
    expect(fuente.match(/\blienzoVisible\(/g)).toHaveLength(1);
  }
  for await (const archivo of new Bun.Glob('**/*.{svelte,css,ts,js}').scan(raiz)) {
    if (archivo.endsWith('.test.ts')) continue;
    const fuente = await Bun.file(`${raiz}/${archivo}`).text();
    const denunciar = (detalle: string) => faltas.push(`${archivo}: ${detalle}`);
    if ((archivo !== motor && /(?:\.\s*animate\s*\(|\[\s*['"]animate['"]\s*\]|\bnew\s+(?:Animation|KeyframeEffect)\b)/.test(fuente)) ||
      /\bstartViewTransition\s*\(|from\s*['"]svelte\/(?:animate|motion)|<animate(?:Transform|Motion)?\b/.test(fuente)) denunciar('API de animación');
    if (archivo === motor && [...fuente.matchAll(/\.\s*animate\s*\(/g)].length !== 1) denunciar('los fotogramas deben pasar por crearAnimacion');
    if (/\.style\s*\.\s*(?:webkit)?(?:animation|transition)\w*\s*=|\.style\.setProperty\(\s*['"](?:-webkit-)?(?:animation|transition)\b/i.test(fuente)) denunciar('CSS de animación desde JavaScript');
    const cuadros = [...fuente.matchAll(/\brequestAnimationFrame\s*\(/g)].length;
    if (cuadros !== (cuadrosPermitidos[archivo] ?? 0)) denunciar(`requestAnimationFrame (${cuadros})`);
    if (!/\.(?:svelte|css)$/.test(archivo)) continue;
    const ast = parse(archivo.endsWith('.css') ? `<style>${fuente}</style>` : fuente, { modern: true });
    const permitidas = new Set<string>();
    const acciones = new Map<string, string>();
    for (const declaracion of ast.instance?.content.body ?? []) {
      if (declaracion.type !== 'ImportDeclaration' || typeof declaracion.source.value !== 'string') continue;
      const ruta = declaracion.source.value;
      const destino = ruta.startsWith('.') ? resolve(dirname(resolve(raiz, archivo)), ruta) : ruta.replace(/^\$lib\//, resolve(raiz, 'lib') + '/');
      for (const spec of declaracion.specifiers) {
        if (spec.type !== 'ImportSpecifier' || spec.imported.type !== 'Identifier') continue;
        if ((destino === resolve(raiz, 'lib/ui/movimiento') && adaptadores.has(spec.imported.name))) {
          permitidas.add(spec.local.name);
        }
        if (destino === resolve(raiz, 'lib/ui/movimiento') && accionesMotor.has(spec.imported.name)) acciones.set(spec.local.name, spec.imported.name);
      }
    }
    visitar(ast.fragment, nodo => {
      if (nodo.type === 'AnimateDirective' || (nodo.type === 'TransitionDirective' && !permitidas.has(nodo.name))) denunciar(nodo.type);
      if (nodo.type === 'StyleDirective' && /^(?:-webkit-)?(?:animation|transition)(?:-|$)/.test(nodo.name)) denunciar(nodo.name);
      if (nodo.type === 'Attribute' && nodo.name === 'style' && estiloSuelto.test(fuente.slice(nodo.start, nodo.end).replace(/^style=['"]?/, ''))) denunciar('estilo de animación en línea');
      if (nodo.type === 'UseDirective' && accionesMotor.has(nodo.name) && !acciones.has(nodo.name)) denunciar(`acción fuera del motor: ${nodo.name}`);
      const atributos: Record<string, any>[] = nodo.attributes ?? [];
      const primaria = atributos.some(a => a.type === 'Attribute' && a.name === 'class' &&
        a.value?.some?.((v: any) => v.type === 'Text' && v.data.split(/\s+/).includes('primaria-vista')));
      const barrido = atributos.some(a => a.type === 'UseDirective' && acciones.get(a.name) === 'relleno');
      if ((barrido && nodo.name !== 'button') || (nodo.name === 'button' && primaria !== barrido)) denunciar('relleno fuera de un botón principal o sin conectar');
    });
    visitar(ast.css, nodo => {
      if (nodo.type === 'Atrule' && nodo.name === 'starting-style') denunciar('@starting-style');
      if (nodo.type === 'Atrule' && /keyframes$/.test(nodo.name)) {
        if (!excepcionesCss[archivo]?.includes(`@keyframes ${nodo.prelude}`)) denunciar(`@keyframes ${nodo.prelude}`);
        visitar(nodo.block, cuadro => {
          if (cuadro.type === 'Declaration' && !['transform', 'opacity'].includes(cuadro.property)) denunciar(`propiedad animada ${cuadro.property}`);
        });
      }
      if (nodo.type !== 'Declaration') return;
      if (/^(?:-webkit-)?transition(?:-|$)/.test(nodo.property)) denunciar(nodo.property);
      if (/^(?:-webkit-)?animation(?:-|$)/.test(nodo.property)
        && !excepcionesCss[archivo]?.includes(nodo.value.trim())) denunciar(`${nodo.property}: ${nodo.value}`);
    });
  }
  expect(faltas).toEqual([]);
});

test('los details conservan la acción y el summary nativo y los diálogos modales conservan su apertura', async () => {
  const faltantes: string[] = [];
  let modales = 0, plegables = 0;
  for await (const archivo of new Bun.Glob('**/*.svelte').scan(raiz)) {
    const fuente = await Bun.file(`${raiz}/${archivo}`).text();
    visitar(parse(fuente, { modern: true }).fragment, nodo => {
      if (nodo.type !== 'RegularElement') return;
      const usa = (nombre: string) => nodo.attributes.some((a: any) => a.type === 'UseDirective' && a.name === nombre);
      if (nodo.name === 'dialog') {
        modales++;
        if (!usa('modalNativo') && !nodo.attributes.some((a: any) => a.type === 'Attribute' && a.name === 'open')) faltantes.push(`${archivo}: dialog`);
      }
      if (nodo.name === 'details') {
        plegables++;
        if (!usa('plegable') || !nodo.fragment.nodes.some((n: any) => n.type === 'RegularElement' && n.name === 'summary')) faltantes.push(`${archivo}: details`);
      }
    });
  }
  expect(modales).toBeGreaterThan(3);
  expect(plegables).toBeGreaterThan(40);
  expect(faltantes).toEqual([]);
});

test('las cuotas usan superficies opacas y las acciones secundarias usan el menú de la barra', async () => {
  const leer = (ruta: string) => Bun.file(new URL(ruta, import.meta.url)).text();
  const cuotas = await leer('../modulos/cuotas/PanelCuotas.svelte');
  const cristal = await leer('./glass.css');
  expect(cuotas).toMatch(/section \{[^}]*background:var\(--panel\)/);
  expect(cristal).not.toMatch(/--cuotas-(fondo|tarjeta)/);
  const trabajos = await leer('../modulos/trabajos/Trabajos.svelte');
  expect(trabajos).toContain('use:plegable={{ popover: true, efecto: menu }}');
  expect(trabajos).toContain('data-cierra-popover');
  expect(trabajos).not.toContain('use:modalNativo');
});


const propiedadProhibida = /^(?:height|width|top|left|margin|padding|grid-template|filter|box-shadow)(?:-|$)/;

function revisarCuadros(fuente: string) {
  const archivo = ts.createSourceFile('movimiento.ts', fuente, ts.ScriptTarget.Latest);
  const hallazgos: string[] = [];
  function propiedades(nodo: ts.Node) {
    if (ts.isObjectLiteralExpression(nodo) || ts.isTypeLiteralNode(nodo)) {
      const miembros = ts.isObjectLiteralExpression(nodo) ? nodo.properties : nodo.members;
      for (const miembro of miembros) {
        const nombre = miembro.name;
        const clave = nombre && (ts.isIdentifier(nombre) || ts.isStringLiteral(nombre)) ? nombre.text : '';
        const css = clave.replace(/[A-Z]/g, letra => `-${letra.toLowerCase()}`);
        if (propiedadProhibida.test(css)) hallazgos.push(clave);
      }
    }
    ts.forEachChild(nodo, propiedades);
  }
  function visitarCodigo(nodo: ts.Node) {
    if (ts.isTypeAliasDeclaration(nodo) && /^Fotograma/.test(nodo.name.text)) propiedades(nodo.type);
    if (ts.isCallExpression(nodo)) {
      const nombre = nodo.expression.getText(archivo);
      const argumento = /^(?:fotograma|fotogramas|crearAnimacion|llevar|desdeRelativo|desde|a)$/.test(nombre)
        ? nodo.arguments[nombre === 'fotograma' ? 0 : 1]
        : nombre.endsWith('.animate') ? nodo.arguments[0] : undefined;
      if (argumento) propiedades(argumento);
    }
    ts.forEachChild(nodo, visitarCodigo);
  }
  visitarCodigo(archivo);
  return hallazgos;
}

test('los fotogramas del motor no animan geometría, filtros ni sombras', async () => {
  const faltas: string[] = [];
  for await (const ruta of new Bun.Glob('**/*.{svelte,ts,js}').scan(raiz)) {
    if (ruta.endsWith('.test.ts')) continue;
    const fuente = await Bun.file(`${raiz}/${ruta}`).text();
    if (!/\b(?:fotograma|fotogramas|Fotograma|crearAnimacion|llevar|desdeRelativo|desde|animate)\b|\ba\s*\(/.test(fuente)) continue;
    const codigo = ruta.endsWith('.svelte')
      ? [...fuente.matchAll(/<script(?:\s[^>]*?)?>([\s\S]*?)<\/script>/g)].map(m => m[1]).join('\n')
      : fuente;
    for (const propiedad of revisarCuadros(codigo)) faltas.push(`${ruta}: ${propiedad}`);
  }
  expect(faltas).toEqual([]);
  expect(revisarCuadros(`fotogramas(el, [{ height: '10px', width: '8px', top: 1, left: 2, marginTop: 3,
    padding: '0', gridTemplateRows: '1fr', 'grid-template-columns': '2fr', filter: 'none', boxShadow: 'none' }]);`))
    .toEqual(['height', 'width', 'top', 'left', 'marginTop', 'padding', 'gridTemplateRows', 'grid-template-columns', 'filter', 'boxShadow']);
});
