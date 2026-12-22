import { expect, test } from 'bun:test';
import type { EstadoObjetivo, EstadoTarea } from '../modulos/persistente/contrato';
import { colorEstado, estadosPorFamilia, familiaDeEstado, tokensFamilia, type FamiliaColor } from './estadoColorModelo';
import { ETIQUETAS_ESTADO_OBJETIVO, ETIQUETAS_ESTADO_TAREA } from '../modulos/persistente/modelo';
import superficies73 from './superficies73.fixture.json';
import { contrastRatio } from '../../../scripts/contraste';

const conocidos = {
  pendiente: 'neutro', esperando_aprobacion: 'atencion', en_curso: 'activo', verificada: 'exito',
  fallida: 'error', fallida_auditoria: 'error', auditoria_incompleta: 'atencion', descartada: 'neutro',
  bloqueada: 'atencion', parcial: 'atencion', pausado: 'atencion', esperando_operador: 'atencion',
  verificado: 'exito', cancelado: 'neutro', bloqueado: 'atencion',
} satisfies Record<EstadoObjetivo | EstadoTarea, FamiliaColor>;

test('todos los estados del contrato tienen una familia y los alias son inequívocos', () => {
  for (const [estado, familia] of Object.entries(conocidos)) expect(familiaDeEstado(estado)).toBe(familia);
  for (const etiquetas of [ETIQUETAS_ESTADO_OBJETIVO, ETIQUETAS_ESTADO_TAREA]) {
    for (const [clave, etiqueta] of Object.entries(etiquetas)) expect(familiaDeEstado(etiqueta)).toBe(familiaDeEstado(clave));
  }
  const estados = Object.values(estadosPorFamilia).flat();
  expect(new Set(estados).size).toBe(estados.length);
  for (const [familia, lista] of Object.entries(estadosPorFamilia)) {
    for (const estado of lista) expect(familiaDeEstado(estado)).toBe(familia as FamiliaColor);
  }
  expect(familiaDeEstado('En curso')).toBe('activo');
  expect(familiaDeEstado('enCurso')).toBe('activo');
  expect(familiaDeEstado('Requiere atención')).toBe('atencion');
  expect(familiaDeEstado('desconocido')).toBe('neutro');
});

test('cada familia tiene un token propio', () => {
  expect(new Set(Object.values(tokensFamilia)).size).toBe(7);
  expect(new Set(['En curso', 'Verificada', 'Detenida', 'Fallida'].map(colorEstado)).size).toBe(4);
});

// Sin excepciones de componentes: QR, máscaras y velos usan tokens de app.css.
const excepcionesLiterales: Record<string, string> = {};
test('ningún componente Svelte contiene colores hex o rgb sueltos', async () => {
  const faltas: string[] = [];
  const raiz = new URL('../../', import.meta.url);
  for await (const ruta of new Bun.Glob('**/*.svelte').scan(raiz.pathname)) {
    const fuente = await Bun.file(new URL(ruta, raiz)).text();
    if (/(?:#[\da-f]{3,8}\b|\brgba?\s*\()/i.test(fuente) && !excepcionesLiterales[ruta]) faltas.push(ruta);
  }
  expect(faltas).toEqual([]);
});

const css = await Bun.file(new URL('../../app.css', import.meta.url)).text();
function tokensTema(tema: 'light' | 'dark') {
  const tokens: Record<string, string> = {};
  for (const regla of css.matchAll(/([^{}]+)\{([^{}]*)\}/g)) {
    const selectores = regla[1].replace(/\/\*[\s\S]*?\*\//g, '').trim().split(',').map(s => s.trim());
    if (!selectores.some(s => s === ':root' || s === `:root[data-theme='${tema}']`)) continue;
    for (const m of regla[2].matchAll(/--([\w-]+):\s*([^;]+);/g)) tokens[m[1]] = m[2].trim();
  }
  const resolver = (valor: string): string => valor.startsWith('var(') ? resolver(tokens[valor.slice(6, -1)]) : valor;
  return (nombre: string) => resolver(tokens[nombre]);
}

for (const tema of ['light', 'dark'] as const) {
  test(`familias distintas y contraste AA con los tokens efectivos del tema ${tema}`, () => {
    const token = tokensTema(tema);
    const tintas = Object.values(tokensFamilia).map(t => token(t.slice(2)));
    expect(new Set(tintas).size).toBe(7);
    for (const tinta of tintas) {
      for (const fondo of ['bg', 'panel', 'lado', 'campo', 'panel-2']) {
        expect(contrastRatio(tinta, token(fondo)), `${tinta} sobre ${fondo}`).toBeGreaterThanOrEqual(4.5);
      }
    }
    expect(contrastRatio(token('sobre-boton-pri'), token('boton-pri'))).toBeGreaterThanOrEqual(4.5);
  });
}

test('pastillas y tiempo real comparten familia, forma y punto del motor', async () => {
  const leer = (ruta: string) => Bun.file(new URL(ruta, import.meta.url)).text();
  const estado = await leer('./PastillaEstado.svelte');
  expect(estado).toContain("familia === 'activo'");
  expect(estado).toContain('<PuntoAgente');
  expect(estado).toContain('pastilla-semantica');
  expect(await leer('./PastillaCategoria.svelte')).toContain('pastilla-semantica categoria-semantica');
  const punto = await leer('./PuntoAgente.svelte');
  for (const requisito of ['bucleLineal(', 'visibilitychange', 'reducido.current', 'movimientoReducido()', 'visible()']) expect(punto).toContain(requisito);
  for (const ruta of ['../modulos/persistente/FasesResumen.svelte',
    '../modulos/hoy/Hoy.svelte']) expect(await leer(ruta)).toContain('<PastillaEstado');
  // Apps escribe el estado junto al nombre; el tono sale de la misma tabla en la fila, la portada y el detalle.
  for (const ruta of ['ListaApps', 'FocoApps', 'InspectorApp']) {
    const apps = await leer(`../modulos/apps/${ruta}.svelte`);
    expect(apps).toContain('estadoVisibleApp(app)');
    expect(apps).toContain('tonoApp[app.claveEstado]');
  }
  for (const ruta of ['../shell/Principal.svelte', '../shell/ListaFuentes.svelte', '../modulos/persistente/LineaTiempoTraza.svelte']) expect(await leer(ruta)).toContain('<PuntoAgente');
});

test('los valores originales de superficies, bordes y textos base se conservan exactamente', () => {
  for (const [nombre, valores] of Object.entries(superficies73)) {
    const actuales = [...css.matchAll(new RegExp(`--${nombre}:\\s*([^;]+);`, 'g'))].map(m => m[1]);
    expect(actuales, nombre).toEqual(valores);
  }
});
