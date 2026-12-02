import { expect, test } from 'bun:test';
import { parse } from 'svelte/compiler';
import {
  NOTA_ALCANCE_CIFRAS,
  etiquetaFuente,
  filtrarYOrdenarEmpresas,
  formatearFechaDato,
  formatearVariacionSemanal,
  insigniaOrigenEmpresa,
  listasRanking,
  mensajeComponentesEmpresa,
  metricaPrincipalRanking,
  nombreListaRanking,
  ordenarRankingLocal,
  resumenConteosEmpresa,
  resumirFuenteFecha,
  separarEmpresasPorOrigen,
  urlExternaSegura,
  validarDetalleEmpresa,
  validarRespuestaEmpresas,
  validarRespuestaRanking,
  validarRespuestaRankingsResumen,
  type DetalleEmpresa,
  type ElementoRanking,
  type RespuestaEmpresas,
  type RespuestaRanking,
  type RespuestaRankingsResumen,
  type ResumenEmpresa,
} from './rankingsModelo';
import { crearServicioRankings } from './rankingsServicio';
import {
  esErrorSinConexion,
  iconoListaRanking,
  inicialesEmpresa,
  tiposFiltroRanking,
} from './rankingsUi';

const itemA: ElementoRanking = {
  posicion: 1,
  catalogoId: 'skills/development/rust-expert',
  idFuente: 'skills/development/rust-expert',
  tipo: 'skills',
  name: 'Experto Rust',
  category: 'development',
  path: 'development/rust-expert',
  downloadsToday: 45,
  downloadsWeek: 210,
  downloadsMonth: 700,
  downloadsTotal: 1_500,
  installersWeek: 120,
  installersPrevWeek: 80,
  deltaInstaladores: 40,
  crecimientoPorcentaje: 50,
  author: 'comunidad',
  license: null,
  skillspector: { score: 95, severity: 'none', recommendation: 'SAFE', issueCount: 0 },
  politica: 'inspeccionable_texto',
  disponibleEnCatalogo: true,
};

const itemB: ElementoRanking = {
  posicion: 2,
  catalogoId: 'agents/team/frontend',
  idFuente: 'a2',
  tipo: 'agents',
  name: 'Arquitecto Frontend',
  category: 'team',
  path: 'team/frontend',
  downloadsToday: 12,
  downloadsWeek: 340,
  downloadsMonth: 900,
  downloadsTotal: 2_800,
  installersWeek: 90,
  installersPrevWeek: 10,
  deltaInstaladores: 80,
  crecimientoPorcentaje: 800,
  author: null,
  license: 'MIT',
  skillspector: null,
  politica: 'inspeccionable_texto',
  disponibleEnCatalogo: false,
};

const empresaOficial: ResumenEmpresa = {
  slug: 'anthropic',
  name: 'Anthropic',
  description: 'Colección oficial de skills y agentes.',
  website: 'https://anthropic.com',
  github: 'anthropics',
  githubUrl: 'https://github.com/anthropics',
  official: true,
  origen: 'oficial',
  installs: 4_200,
  counts: { skills: 8, agents: 3 },
  totalComponentes: 11,
  componentesDeclarados: 2,
  componentesResueltos: 2,
  estadoComponentes: 'completos',
  lastAdded: '2026-11-29',
};

const empresaComunidad: ResumenEmpresa = {
  slug: 'vercel-community',
  name: 'Vercel Comunidad',
  description: 'Plantillas de la comunidad para despliegue.',
  website: 'https://vercel.com',
  github: 'vercel',
  githubUrl: 'https://github.com/vercel',
  official: false,
  origen: 'comunidad',
  installs: 1_900,
  counts: { skills: 4, mcps: 2 },
  totalComponentes: 6,
  componentesDeclarados: 0,
  componentesResueltos: 0,
  estadoComponentes: 'no_disponibles',
  lastAdded: '2026-11-30',
};

const respuestaRankingEjemplo: RespuestaRanking = {
  version: 1,
  lista: 'dia',
  tipo: 'todos',
  fuente: 'https://aitmpl.com/trending-data.json',
  fechaDato: '2026-11-30T10:00:00Z',
  actualizadoEn: 1_796_032_800,
  desdeCache: true,
  aviso: '',
  alcanceCifras: NOTA_ALCANCE_CIFRAS,
  total: 2,
  limite: 25,
  tiposDisponibles: ['agents', 'skills'],
  items: [itemA, itemB],
};

const respuestaResumenEjemplo: RespuestaRankingsResumen = {
  version: 1,
  tipo: 'todos',
  limite: 10,
  fuente: 'https://aitmpl.com/trending-data.json',
  fechaDato: '2026-11-30T10:00:00Z',
  actualizadoEn: 1_796_032_800,
  desdeCache: false,
  aviso: '',
  alcanceCifras: NOTA_ALCANCE_CIFRAS,
  tiposDisponibles: ['agents', 'skills'],
  dia: [itemA],
  semana: [itemB],
  subida: [itemB],
  instalados: [itemB, itemA],
};

const respuestaEmpresasEjemplo: RespuestaEmpresas = {
  version: 1,
  origen: 'todas',
  orden: 'instalaciones',
  fuente: 'https://aitmpl.com/companies.json',
  fechaDato: '2026-11-30',
  actualizadoEn: 1_796_032_800,
  desdeCache: false,
  aviso: '',
  alcanceCifras: NOTA_ALCANCE_CIFRAS,
  totalEmpresas: 2,
  totalOficiales: 1,
  totalComunidad: 1,
  totalFiltradas: 2,
  items: [empresaOficial, empresaComunidad],
};

const detalleEmpresaEjemplo: DetalleEmpresa = {
  version: 1,
  fuente: 'https://aitmpl.com/companies.json',
  fechaDato: '2026-11-30',
  actualizadoEn: 1_796_032_800,
  desdeCache: true,
  aviso: '',
  alcanceCifras: NOTA_ALCANCE_CIFRAS,
  empresa: empresaComunidad,
  componentesDeclarados: [],
  componentes: [],
  componentesNoResueltos: [],
};

test('fecha del dato con zona duplicada se presenta legible y con zona explícita', () => {
  const fecha = formatearFechaDato('2026-12-01T03:14:12.382674+00:00Z', 0);
  expect(fecha).toBe(formatearFechaDato('2026-12-01T03:14:12.382674+00:00', 0));
  expect(fecha).toContain('1 dic 2026');
  expect(fecha).toMatch(/\b0?3:14 UTC$/);
  expect(fecha).not.toContain('382674');
  expect(formatearFechaDato('2026-12-01T05:14:12+02:00Z', 0)).toBe(fecha);
  expect(formatearFechaDato('2026-11-30', 0)).toBe('30 nov 2026');
  expect(formatearFechaDato('fecha desconocida', 0)).toBe('fecha desconocida');
});

test('cubre las cuatro listas de ranking, métricas, crecimiento y metadatos de fuente y fecha', () => {
  expect(listasRanking.map(l => l.id)).toEqual(['dia', 'semana', 'subida', 'instalados']);
  expect(nombreListaRanking('subida')).toBe('En subida');

  expect(metricaPrincipalRanking(itemA, 'dia')).toEqual({ valor: '45', etiqueta: 'hoy' });
  expect(metricaPrincipalRanking(itemB, 'semana').etiqueta).toBe('esta semana');
  expect(metricaPrincipalRanking(itemA, 'subida').valor).toContain('+40');
  expect(metricaPrincipalRanking(itemA, 'subida').valor).toContain('+50 %');
  expect(metricaPrincipalRanking(itemB, 'instalados').etiqueta).toBe('en catálogo');

  expect(formatearVariacionSemanal(0, 0)).toBe('Sin cambio');
  expect(formatearVariacionSemanal(null, null)).toBe('Sin dato previo');
  expect(formatearVariacionSemanal(15, null)).toBe('+15');

  const meta = resumirFuenteFecha(respuestaRankingEjemplo);
  expect(meta.nombreFuente).toBe('aitmpl.com/trending-data.json');
  expect(meta.desdeCache).toBe(true);
  expect(meta.alcanceCifras).toContain('aitmpl.com');
  expect(meta.fechaTexto).not.toBe('Sin fecha');
  expect(etiquetaFuente('https://www.aitmpl.com/companies.json')).toBe('www.aitmpl.com/companies.json');
  expect(formatearFechaDato(null, 1_796_032_800)).not.toBe('Sin fecha');

  const porSemana = ordenarRankingLocal([itemA, itemB], 'semana');
  expect(porSemana.map(i => i.path)).toEqual(['team/frontend', 'development/rust-expert']);
  expect(porSemana.map(i => i.posicion)).toEqual([1, 2]);

  const porSubida = ordenarRankingLocal([itemA, itemB], 'subida');
  expect(porSubida[0].path).toBe('team/frontend');
});

test('el conteo oficial distingue colecciones mixtas y permite el filtro comunidad', () => {
  const mixta = { ...empresaOficial, official: true, componentesOficiales: 1, componentesComunidad: 28 };
  expect(insigniaOrigenEmpresa(true, 1, 28).etiqueta).toBe('Oficiales y comunidad');
  expect(insigniaOrigenEmpresa(true, 1, 28).detalle).toContain('no a toda la colección');
  expect(filtrarYOrdenarEmpresas([mixta], { origen: 'comunidad' })).toHaveLength(1);
  expect(filtrarYOrdenarEmpresas([mixta], { origen: 'oficial' })).toHaveLength(1);
  expect(validarRespuestaEmpresas({ ...respuestaEmpresasEjemplo, items: [mixta] }).items[0].componentesComunidad).toBe(28);
  expect(() => validarRespuestaEmpresas({ ...respuestaEmpresasEjemplo, items: [{ ...mixta, componentesOficiales: -1 }] })).toThrow();
});

test('distingue empresas oficiales y comunidad, filtra y nunca inventa componentes', () => {
  expect(insigniaOrigenEmpresa(true)).toMatchObject({ clase: 'trabajando', etiqueta: 'Oficial' });
  expect(insigniaOrigenEmpresa(false)).toMatchObject({ clase: 'hecha', etiqueta: 'Comunidad' });

  const separadas = separarEmpresasPorOrigen([empresaOficial, empresaComunidad]);
  expect(separadas.oficiales).toHaveLength(1);
  expect(separadas.comunidad).toHaveLength(1);

  expect(filtrarYOrdenarEmpresas([empresaOficial, empresaComunidad], { origen: 'oficial' }).map(e => e.slug))
    .toEqual(['anthropic']);
  expect(filtrarYOrdenarEmpresas([empresaOficial, empresaComunidad], { origen: 'comunidad' }).map(e => e.slug))
    .toEqual(['vercel-community']);
  expect(filtrarYOrdenarEmpresas([empresaOficial, empresaComunidad], { orden: 'recientes' }).map(e => e.slug))
    .toEqual(['vercel-community', 'anthropic']);
  expect(filtrarYOrdenarEmpresas([empresaOficial, empresaComunidad], { texto: 'despliegue' }).map(e => e.slug))
    .toEqual(['vercel-community']);

  const conteos = resumenConteosEmpresa(empresaOficial.counts);
  expect(conteos[0]).toEqual({ tipo: 'skills', nombre: 'Skills', cantidad: 8 });
  expect(conteos[1]).toEqual({ tipo: 'agents', nombre: 'Agentes', cantidad: 3 });

  expect(mensajeComponentesEmpresa('no_disponibles', 0, 0)).toMatchObject({
    disponibles: false,
    detalle: 'La fuente no especifica qué componentes pertenecen a esta empresa.',
  });
  expect(mensajeComponentesEmpresa('sin_catalogo', 3, 0).disponibles).toBe(false);
  expect(mensajeComponentesEmpresa('parciales', 3, 2).disponibles).toBe(true);
  expect(mensajeComponentesEmpresa('completos', 2, 2).disponibles).toBe(true);

  expect(urlExternaSegura('https://anthropic.com')).toBe('https://anthropic.com/');
  expect(urlExternaSegura('javascript:alert(1)')).toBeNull();
  expect(urlExternaSegura('https://user:pass@anthropic.com')).toBeNull();
});

test('valida contratos IPC de rankings y empresas y rechaza respuestas rotas', () => {
  expect(validarRespuestaRanking(respuestaRankingEjemplo).items).toHaveLength(2);
  expect(validarRespuestaRankingsResumen(respuestaResumenEjemplo).instalados).toHaveLength(2);
  expect(validarRespuestaEmpresas(respuestaEmpresasEjemplo).totalOficiales).toBe(1);
  expect(validarDetalleEmpresa(detalleEmpresaEjemplo).empresa.estadoComponentes).toBe('no_disponibles');

  expect(() => validarRespuestaRanking({ lista: 'invalida', fuente: 'https://aitmpl.com' })).toThrow();
  expect(() => validarRespuestaRanking({ ...respuestaRankingEjemplo, fuente: '' })).toThrow();
  expect(() => validarRespuestaRankingsResumen({ fuente: 'https://aitmpl.com', dia: [] })).toThrow();
  expect(() => validarRespuestaEmpresas({ ...respuestaEmpresasEjemplo, origen: 'otro' })).toThrow();
  expect(() =>
    validarDetalleEmpresa({
      ...detalleEmpresaEjemplo,
      empresa: { ...empresaComunidad, estadoComponentes: 'inventado' },
    }),
  ).toThrow();
});

test('servicio diferido no invoca al crearse y delega acciones de rankings y empresas', async () => {
  const llamadas: [string, Record<string, unknown>][] = [];
  const servicio = crearServicioRankings({
    invocar: async (accion, datos) => {
      llamadas.push([accion, datos]);
      if (accion === 'ranking') return respuestaRankingEjemplo;
      if (accion === 'rankings_resumen') return respuestaResumenEjemplo;
      if (accion === 'empresas') return respuestaEmpresasEjemplo;
      if (accion === 'empresa_detalle') return detalleEmpresaEjemplo;
      if (accion === 'abrir_url_empresa') return { version: 1, abierta: true };
      throw new Error('acción inesperada');
    },
  });

  expect(llamadas).toHaveLength(0);

  const r = await servicio.consultarRanking({ lista: 'dia', tipo: 'skills', limite: 15 }, true);
  expect(r.fuente).toBe('https://aitmpl.com/trending-data.json');
  expect(llamadas[0]).toEqual(['ranking', { forzar: true, lista: 'dia', tipo: 'skills', limite: 15 }]);

  const resumen = await servicio.consultarResumenRankings('todos', 10, false);
  expect(resumen.dia).toHaveLength(1);
  expect(llamadas[1]).toEqual(['rankings_resumen', { forzar: false, limite: 10 }]);

  const emps = await servicio.consultarEmpresas({ origen: 'oficial', orden: 'componentes', texto: 'anth' });
  expect(emps.totalEmpresas).toBe(2);
  expect(llamadas[2]).toEqual([
    'empresas',
    { forzar: false, origen: 'oficial', texto: 'anth', orden: 'componentes' },
  ]);

  const det = await servicio.obtenerDetalleEmpresa('Vercel-Community', { cargarCatalogo: false });
  expect(det.empresa.slug).toBe('vercel-community');
  expect(llamadas[3]).toEqual([
    'empresa_detalle',
    { slug: 'vercel-community', forzar: false, cargarCatalogo: false },
  ]);

  await expect(servicio.obtenerDetalleEmpresa('../malo')).rejects.toThrow('Selecciona una empresa válida.');

  await servicio.abrirUrlEmpresa('https://anthropic.com');
  expect(llamadas[4]).toEqual(['abrir_url_empresa', { url: 'https://anthropic.com/' }]);
  await expect(servicio.abrirUrlEmpresa('http://anthropic.com')).rejects.toThrow('HTTPS');
  await expect(servicio.abrirUrlEmpresa('javascript:alert(1)')).rejects.toThrow('HTTPS');
});

test('utilidades de interfaz L2 generan iniciales sin logos, ordenan tipos y detectan estado sin conexión', () => {
  expect(inicialesEmpresa('Anthropic')).toBe('AN');
  expect(inicialesEmpresa('Vercel Comunidad')).toBe('VC');
  expect(inicialesEmpresa('claude-code')).toBe('CC');
  expect(inicialesEmpresa('   ')).toBe('?');

  expect(iconoListaRanking('dia')).toBe('fijar');
  expect(iconoListaRanking('semana')).toBe('cal');
  expect(iconoListaRanking('subida')).toBe('onda');
  expect(iconoListaRanking('instalados')).toBe('descargar');

  expect(tiposFiltroRanking(['mcps', 'skills', 'agents'])).toEqual([
    { id: 'skills', nombre: 'Skills' },
    { id: 'agents', nombre: 'Agentes' },
    { id: 'mcps', nombre: 'MCPs' },
  ]);

  expect(esErrorSinConexion('Error cualquiera', true)).toBe(true);
  expect(esErrorSinConexion('Sin conexión con aitmpl.com', false)).toBe(true);
  expect(esErrorSinConexion('No se pudo conectar al servidor', false)).toBe(true);
  expect(esErrorSinConexion('Formato inesperado', false)).toBe(false);
});

test('componentes de rankings y empresas son Svelte 5 válidos, sin logos, sin HTML inseguro y solo con tokens', async () => {
  const archivos = [
    './Skills.svelte',
    './BannerFuenteRankings.svelte',
    './FilaRanking.svelte',
    './RankingsBiblioteca.svelte',
    './TarjetaEmpresa.svelte',
    './DetalleEmpresa.svelte',
    './EmpresasBiblioteca.svelte',
  ];

  for (const archivo of archivos) {
    const codigo = await Bun.file(new URL(archivo, import.meta.url)).text();
    expect(() => parse(codigo, { modern: true })).not.toThrow();
    expect(codigo).not.toContain('{@html');
    expect(codigo).not.toMatch(/setInterval|<img/);
    const estilo = codigo.match(/<style>([\s\S]*?)<\/style>/)?.[1] ?? '';
    expect(estilo).not.toMatch(/#[0-9a-fA-F]{3,8}\b|rgb\(|rgba\(|hsl\(/);
    expect(codigo.split('\n').length).toBeLessThan(400);
  }

  const skills = await Bun.file(new URL('./Skills.svelte', import.meta.url)).text();
  expect(skills).toContain("$state<SeccionPanel>('catalogo')");
});
