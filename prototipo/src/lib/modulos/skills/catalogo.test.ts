import { expect, test } from 'bun:test';
import { parse } from 'svelte/compiler';
import {
  descripcionPolitica,
  formatearBytes,
  insigniaSeguridad,
  nombreTipo,
  textoAutor,
  textoLicencia,
  tiposPrincipales,
  validarDetalleElemento,
  validarRespuestaArchivo,
  validarRespuestaCatalogo,
} from './catalogoModelo';
import { crearServicioCatalogo, limpiarErrorBiblioteca } from './catalogoServicio';

const respuestaCatalogoEjemplo = {
  version: 1,
  fuente: 'https://aitmpl.com/components.json',
  actualizadoEn: 1_795_910_400,
  desdeCache: true,
  aviso: '',
  totalCatalogo: 990,
  totalFiltrados: 2,
  pagina: 1,
  totalPaginas: 1,
  limite: 48,
  conteos: {
    skills: 990,
    agents: 424,
    commands: 288,
    mcps: 173,
    plugins: 14,
    settings: 88,
    hooks: 65,
    mods: 51,
  },
  categorias: ['development', 'security'],
  items: [
    {
      id: 'skills/development/rust-expert',
      tipo: 'skills',
      name: 'Experto Rust',
      path: 'development/rust-expert',
      category: 'development',
      descriptionCorta: 'Guía de Rust seguro.',
      author: 'comunidad',
      license: null,
      downloads: 420,
      skillspector: { score: 96, severity: 'none', recommendation: 'SAFE', issueCount: 0 },
      politica: 'inspeccionable_texto',
      archivosCantidad: 2,
    },
  ],
};

const detalleEjemplo = {
  versionDatos: 1,
  id: 'skills/development/rust-expert',
  tipo: 'skills',
  name: 'Experto Rust',
  path: 'development/rust-expert',
  category: 'development',
  description: 'Guía completa de Rust seguro.',
  author: null,
  repo: 'davila7/claude-code-templates',
  repoGithub: ['davila7', 'claude-code-templates'],
  version: '1.0.0',
  license: null,
  keywords: ['rust'],
  downloads: 420,
  references: ['references/guia.md'],
  skillspector: { score: 96, severity: 'none', recommendation: 'SAFE', issueCount: 0 },
  installCommand: null,
  contains: null,
  source: null,
  politica: 'inspeccionable_texto',
  archivos: [
    {
      nombre: 'SKILL.md',
      rutaRepo: 'cli-tool/components/skills/development/rust-expert/SKILL.md',
      candidatosRepo: ['cli-tool/components/skills/development/rust-expert/SKILL.md'],
      principal: true,
    },
  ],
};

test('cubre las ocho categorías principales, licencia sin dato y revisión de seguridad', () => {
  expect(tiposPrincipales.map(t => t.id)).toEqual([
    'skills',
    'agents',
    'commands',
    'mcps',
    'plugins',
    'settings',
    'hooks',
    'mods',
  ]);
  expect(nombreTipo('settings')).toBe('Ajustes');
  expect(textoLicencia(null)).toBe('Sin dato');
  expect(textoLicencia('   ')).toBe('Sin dato');
  expect(textoLicencia('MIT')).toBe('MIT');
  expect(textoAutor(undefined)).toBe('Sin dato');
  expect(textoAutor('equipo')).toBe('equipo');

  expect(insigniaSeguridad(null)).toMatchObject({ clase: 'hecha', bloqueado: false });
  expect(insigniaSeguridad({ score: 95, severity: 'none', recommendation: 'SAFE', issueCount: 0 }))
    .toMatchObject({ clase: 'trabajando', bloqueado: false });
  expect(insigniaSeguridad({ score: 60, severity: 'medium', recommendation: 'CAUTION', issueCount: 2 }))
    .toMatchObject({ clase: 'necesita', bloqueado: false });
  expect(insigniaSeguridad({ score: 10, severity: 'critical', recommendation: 'DO_NOT_INSTALL', issueCount: 5 }))
    .toMatchObject({ clase: 'error', bloqueado: true });

  expect(descripcionPolitica('inspeccionable_texto', true)).toContain('Bloqueado');
  expect(descripcionPolitica('requiere_aprobacion_reforzada', false)).toContain('reforzada');
  expect(descripcionPolitica('solo_lectura', false)).toContain('Solo lectura');
  expect(formatearBytes(512)).toBe('512 B');
  expect(formatearBytes(2048)).toBe('2.0 KiB');
});

test('valida contratos IPC y rechaza respuestas rotas', () => {
  expect(validarRespuestaCatalogo(respuestaCatalogoEjemplo).totalCatalogo).toBe(990);
  expect(() => validarRespuestaCatalogo({})).toThrow();
  expect(validarDetalleElemento(detalleEjemplo).archivos).toHaveLength(1);
  expect(() => validarDetalleElemento({ id: 'x' })).toThrow();
  expect(
    validarRespuestaArchivo({
      version: 1,
      id: 'skills/development/rust-expert',
      rutaRepo: 'cli-tool/components/skills/development/rust-expert/SKILL.md',
      nombre: 'SKILL.md',
      fuente: 'https://raw.githubusercontent.com/davila7/claude-code-templates/main/cli-tool/components/skills/development/rust-expert/SKILL.md',
      actualizadoEn: 1_795_910_400,
      sha256: 'abc123',
      bytes: 12,
      contenido: '# SKILL',
      desdeCache: false,
      aviso: '',
    }).contenido,
  ).toBe('# SKILL');
  expect(() => validarRespuestaArchivo({ contenido: 123 })).toThrow();
});

test('servicio diferido delega catálogo, detalle, archivo y GitHub al comando biblioteca', async () => {
  const llamadas: [string, Record<string, unknown>][] = [];
  const servicio = crearServicioCatalogo({
    invocar: async (accion, datos) => {
      llamadas.push([accion, datos]);
      if (accion === 'buscar') return respuestaCatalogoEjemplo;
      if (accion === 'detalle') return detalleEjemplo;
      if (accion === 'archivo') {
        return {
          version: 1,
          id: detalleEjemplo.id,
          rutaRepo: detalleEjemplo.archivos[0].rutaRepo,
          nombre: 'SKILL.md',
          fuente: 'https://raw.githubusercontent.com/davila7/claude-code-templates/main/cli-tool/components/skills/development/rust-expert/SKILL.md',
          actualizadoEn: 1_795_910_400,
          sha256: '0123456789abcdef',
          bytes: 18,
          contenido: '# Experto Rust\nOk',
          desdeCache: false,
          aviso: '',
        };
      }
      if (accion === 'github_buscar') {
        return { fecha: 1_795_910_400_000, repos: [], parcial: false, cache: true, aviso: '' };
      }
      throw new Error('acción inesperada');
    },
  });

  expect(llamadas).toHaveLength(0);
  const lista = await servicio.consultarCatalogo({ tipo: 'skills', grupo: 'desarrollo', seguridad: 'DO_NOT_INSTALL', mostrarBloqueadas: true, texto: 'rust', pagina: 2, limite: 48 }, true);
  expect(lista.items[0].name).toBe('Experto Rust');
  expect(llamadas[0]).toEqual(['buscar', { forzar: true, tipo: 'skills', grupo: 'desarrollo', seguridad: 'DO_NOT_INSTALL', mostrarBloqueadas: true, texto: 'rust', pagina: 2, limite: 48 }]);

  const det = await servicio.obtenerDetalle(detalleEjemplo.id);
  expect(det.name).toBe('Experto Rust');
  expect(llamadas[1]).toEqual(['detalle', { id: detalleEjemplo.id }]);

  const arch = await servicio.obtenerArchivo(detalleEjemplo.id, detalleEjemplo.archivos[0].rutaRepo, false);
  expect(arch.contenido).toContain('Experto Rust');
  expect(llamadas[2]).toEqual([
    'archivo',
    { id: detalleEjemplo.id, rutaRepo: detalleEjemplo.archivos[0].rutaRepo, forzar: false },
  ]);

  const gh = await servicio.consultarGithub({ vista: 'estrellas' });
  expect(gh.cache).toBe(true);
  expect(llamadas[3]).toEqual(['github_buscar', { vista: 'estrellas', forzar: false }]);

  expect(limpiarErrorBiblioteca('BIBLIOTECA_RED: sin conexión', 'respaldo')).toBe('sin conexión');
});

test('componentes nuevos usan solo tokens de app.css y son válidos en Svelte 5', async () => {
  for (const archivo of ['./Skills.svelte', './CatalogoBiblioteca.svelte', './DetalleElemento.svelte', './ExploradorGithub.svelte']) {
    const codigo = await Bun.file(new URL(archivo, import.meta.url)).text();
    expect(() => parse(codigo, { modern: true })).not.toThrow();
    const estilo = codigo.match(/<style>([\s\S]*?)<\/style>/)?.[1] ?? '';
    expect(estilo).not.toMatch(/#[0-9a-fA-F]{3,8}\b|rgb\(|rgba\(|hsl\(/);
  }
});
