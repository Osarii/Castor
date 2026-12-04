import { expect, test } from 'bun:test';
import { parse } from 'svelte/compiler';
import { fileURLToPath } from 'node:url';

const raiz = fileURLToPath(new URL('../../', import.meta.url));
const excepcionesCss: Record<string, readonly string[]> = {
  'app.css': ['@keyframes gira', 'gira 1s linear infinite'],
  'lib/ui/base.css': ['@keyframes brillo', 'brillo 1.4s ease-in-out infinite'],
  'lib/shell/IconoEstado.svelte': ['gira 1.1s linear infinite', 'none'],
  'lib/shell/VentanaEscritorio.svelte': ['none'],
  'lib/ui/botones/BotonNuevo.svelte': ['@keyframes gira', 'gira .7s linear infinite', 'none'],
  'lib/ui/Actualizacion.svelte': ['@keyframes pulso', 'pulso 1.5s ease-in-out infinite'],
  'lib/ui/TrazaAgente.svelte': ['@keyframes pulso', 'pulso 1.5s ease-in-out infinite alternate', 'none'],
  'lib/ui/Grabador.svelte': ['@keyframes pulso-rec', 'pulso-rec 1.4s ease-out infinite', 'none'],
  'lib/modulos/asistente/OrbeEntrada.svelte': ['@keyframes mo-dot', 'mo-dot 1.2s linear infinite', '150ms', '300ms', 'none'],
  'lib/modulos/design/design-mode.css': ['@keyframes browser-pulse', 'browser-pulse 1s ease-in-out infinite alternate', 'none'],
  'lib/ui/accesibilidad.css': ['none !important', 'paused !important'],
};
const cuadrosPermitidos: Record<string, number> = {
  'lib/shell/movimiento.ts': 2,
  'lib/shell/VentanaEscritorio.svelte': 1,
  'lib/shell/Ventana.svelte': 1,
  'lib/modulos/internet/geometria.ts': 1,
  'lib/modulos/chat/ListaMensajes.svelte': 1,
  'lib/modulos/chat/CompositorChat.svelte': 2,
  'lib/modulos/terminal/sesion.ts': 1,
  'lib/modulos/diagnostico/servicio.ts': 2,
  'movil/vistas/EscanearQrMovil.svelte': 2,
  'lib/modulos/fondo-video/ReproductorFondoVideo.svelte': 1,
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

test('src solo conserva los indicadores y la coordinación por cuadro del inventario', async () => {
  const inventario = await Bun.file(new URL('../../../docs/inventario-animaciones.md', import.meta.url)).text();
  const conservadas = inventario.split('\n').filter(linea => linea.includes('conservada:'));
  const faltas: string[] = [];
  for (const archivo of [...Object.keys(excepcionesCss), ...Object.keys(cuadrosPermitidos)]) {
    expect(conservadas.some(linea => linea.includes(`src/${archivo}:`)), archivo).toBe(true);
  }
  for await (const archivo of new Bun.Glob('**/*.{svelte,css,ts,js}').scan(raiz)) {
    if (archivo.endsWith('.test.ts')) continue;
    const fuente = await Bun.file(`${raiz}/${archivo}`).text();
    const denunciar = (detalle: string) => faltas.push(`${archivo}: ${detalle}`);
    if (/\.\s*animate\s*\(|\bstartViewTransition\s*\(|svelte\/(?:transition|animate|motion)|<animate(?:Transform|Motion)?\b/.test(fuente)) denunciar('API de animación');
    if (archivo !== 'lib/ui/animar.ts' && /from\s+['"][^'"]+\/animar['"]/.test(fuente)) denunciar('uso de animar.ts');
    const cuadros = [...fuente.matchAll(/\brequestAnimationFrame\s*\(/g)].length;
    if (cuadros !== (cuadrosPermitidos[archivo] ?? 0)) denunciar(`requestAnimationFrame (${cuadros})`);
    if (!/\.(?:svelte|css)$/.test(archivo)) continue;
    const ast = parse(archivo.endsWith('.css') ? `<style>${fuente}</style>` : fuente, { modern: true });
    visitar(ast.fragment, nodo => {
      if (['TransitionDirective', 'AnimateDirective'].includes(nodo.type)) denunciar(nodo.type);
    });
    visitar(ast.css, nodo => {
      if (nodo.type === 'Atrule' && nodo.name === 'starting-style') denunciar('@starting-style');
      if (nodo.type === 'Atrule' && /keyframes$/.test(nodo.name)
        && !excepcionesCss[archivo]?.includes(`@keyframes ${nodo.prelude}`)) denunciar(`@keyframes ${nodo.prelude}`);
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

test('las cuotas usan superficies opacas y el índice conserva modal y cierre por Escape', async () => {
  const leer = (ruta: string) => Bun.file(new URL(ruta, import.meta.url)).text();
  const uso = await leer('../shell/UsoIa.svelte');
  const cuotas = await leer('../modulos/cuotas/PanelCuotas.svelte');
  const cristal = await leer('./glass.css');
  expect(uso).toMatch(/\.detalle\{[^}]*background:var\(--panel\)/);
  expect(cuotas).toMatch(/section \{[^}]*background:var\(--panel\)/);
  expect(cristal).not.toMatch(/--cuotas-(fondo|tarjeta)/);
  const trabajos = await leer('../modulos/trabajos/Trabajos.svelte');
  expect(trabajos).toContain('use:modalNativo');
  expect(trabajos).toContain('oncancel={(e) => { e.preventDefault(); indiceAbierto = false; }}');
  expect(trabajos).not.toContain('dialogo?.close()');
});
