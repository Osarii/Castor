import { expect, test } from 'bun:test';
import { parse } from 'svelte/compiler';
import {
  NOTA_ALMACENAMIENTO_QUIMERA,
  claseEstadoCambio,
  esTipoInstalable,
  etiquetaEstadoCambio,
  formatearCommitCorto,
  formatearShaCorto,
  progresoRevisionArchivos,
  puedeAprobarPropuesta,
  puedeInstalarElemento,
  resolverProyectoDestino,
  validarDetalleInstalado,
  validarElementoInstalado,
  validarPropuestaInstalacion,
  validarProyectoIdCliente,
  validarRespuestaInstalados,
  type DetalleInstalado,
  type ElementoInstalado,
  type PropuestaInstalacion,
  type RespuestaInstalados,
} from './instalacionModelo';
import { crearServicioInstalacion } from './instalacionServicio';

const COMMIT_A = '0123456789abcdef0123456789abcdef01234567';
const SHA_A = 'a'.repeat(64);
const SHA_B = 'b'.repeat(64);
const SHA_TOTAL = 'c'.repeat(64);

const propuestaEjemplo: PropuestaInstalacion = {
  version: 1,
  propuestaId: 'prop-1234567890abcdef',
  proyectoId: 'proy-alpha',
  proyectoNombre: 'Proyecto Alpha',
  elementoId: 'skills/development/rust-expert',
  tipo: 'skills',
  name: 'Experto Rust',
  path: 'development/rust-expert',
  category: 'development',
  description: 'Guía de Rust seguro.',
  author: 'comunidad',
  repo: 'davila7/claude-code-templates',
  versionElemento: '1.0.0',
  license: null,
  skillspector: { score: 72, severity: 'medium', recommendation: 'CAUTION', issueCount: 2 },
  requiereConfirmarPrecaucion: true,
  fuenteRepo: 'davila7/claude-code-templates',
  commitSha: COMMIT_A,
  commitFecha: '2026-12-01T00:00:00Z',
  sha256Total: SHA_TOTAL,
  bytesTotales: 44,
  creadaEn: 1_796_032_800,
  esActualizacion: false,
  hayCambios: true,
  commitAnterior: null,
  sha256Anterior: null,
  archivos: [
    {
      nombre: 'SKILL.md',
      rutaRelativa: 'SKILL.md',
      rutaRepo: 'cli-tool/components/skills/development/rust-expert/SKILL.md',
      sha256: SHA_A,
      bytes: 20,
      contenido: '# Experto Rust\nRegla',
      estadoCambio: 'nuevo',
    },
    {
      nombre: 'references/guia.md',
      rutaRelativa: 'references/guia.md',
      rutaRepo: 'cli-tool/components/skills/development/rust-expert/references/guia.md',
      sha256: SHA_B,
      bytes: 24,
      contenido: 'Referencia de borrowing.',
      estadoCambio: 'nuevo',
    },
  ],
  archivosEliminados: [],
};

const elementoInstaladoEjemplo: ElementoInstalado = {
  id: 'skills/development/rust-expert',
  tipo: 'skills',
  name: 'Experto Rust',
  path: 'development/rust-expert',
  category: 'development',
  description: 'Guía de Rust seguro.',
  author: 'comunidad',
  repo: 'davila7/claude-code-templates',
  version: '1.0.0',
  license: null,
  skillspector: { score: 72, severity: 'medium', recommendation: 'CAUTION', issueCount: 2 },
  fuenteRepo: 'davila7/claude-code-templates',
  commitSha: COMMIT_A,
  commitFecha: '2026-12-01T00:00:00Z',
  sha256Total: SHA_TOTAL,
  bytesTotales: 44,
  instaladoEn: 1_796_032_800,
  actualizadoEn: 1_796_032_800,
  archivos: [
    {
      nombre: 'SKILL.md',
      rutaRelativa: 'SKILL.md',
      rutaRepo: 'cli-tool/components/skills/development/rust-expert/SKILL.md',
      sha256: SHA_A,
      bytes: 20,
    },
    {
      nombre: 'references/guia.md',
      rutaRelativa: 'references/guia.md',
      rutaRepo: 'cli-tool/components/skills/development/rust-expert/references/guia.md',
      sha256: SHA_B,
      bytes: 24,
    },
  ],
};

const respuestaInstaladosEjemplo: RespuestaInstalados = {
  version: 1,
  proyectoId: 'proy-alpha',
  proyectoNombre: 'Proyecto Alpha',
  ubicacion: 'datos-quimera/biblioteca/proyectos/abcdef123456',
  total: 1,
  conteos: { skills: 1, agents: 0, commands: 0 },
  elementos: [elementoInstaladoEjemplo],
};

const detalleInstaladoEjemplo: DetalleInstalado = {
  version: 1,
  proyectoId: 'proy-alpha',
  proyectoNombre: 'Proyecto Alpha',
  ubicacion: 'datos-quimera/biblioteca/proyectos/abcdef123456',
  elemento: elementoInstaladoEjemplo,
  archivos: [
    {
      nombre: 'SKILL.md',
      rutaRelativa: 'SKILL.md',
      rutaRepo: 'cli-tool/components/skills/development/rust-expert/SKILL.md',
      sha256: SHA_A,
      bytes: 20,
      contenido: '# Experto Rust\nRegla',
      integro: true,
    },
  ],
};

test('aplica política de tipos instalables, bloqueo DO_NOT_INSTALL y aviso CAUTION', () => {
  expect(esTipoInstalable('skills')).toBe(true);
  expect(esTipoInstalable('agents')).toBe(true);
  expect(esTipoInstalable('commands')).toBe(true);
  for (const noInst of ['mcps', 'plugins', 'settings', 'hooks', 'mods', 'templates', 'loops', 'sandbox'] as const) {
    expect(esTipoInstalable(noInst)).toBe(false);
    expect(puedeInstalarElemento(noInst, null).permitido).toBe(false);
  }

  expect(
    puedeInstalarElemento('skills', { score: 10, severity: 'critical', recommendation: 'DO_NOT_INSTALL', issueCount: 4 }),
  ).toMatchObject({ permitido: false, bloqueado: true });

  expect(
    puedeInstalarElemento('agents', { score: 70, severity: 'medium', recommendation: 'CAUTION', issueCount: 1 }),
  ).toMatchObject({ permitido: true, bloqueado: false, requierePrecaucion: true });

  expect(
    puedeInstalarElemento('commands', { score: 96, severity: 'none', recommendation: 'SAFE', issueCount: 0 }),
  ).toMatchObject({ permitido: true, bloqueado: false, requierePrecaucion: false });

  expect(NOTA_ALMACENAMIENTO_QUIMERA).toContain('~/.claude');
  expect(etiquetaEstadoCambio('modificado')).toBe('Modificado');
  expect(claseEstadoCambio('eliminado')).toBe('error');
  expect(formatearCommitCorto(COMMIT_A)).toBe('0123456');
  expect(formatearShaCorto(SHA_TOTAL)).toBe('c'.repeat(12));
});

test('exige revisar todos los archivos y confirmar CAUTION antes de aprobar', () => {
  const parcial = progresoRevisionArchivos(propuestaEjemplo, ['SKILL.md']);
  expect(parcial).toMatchObject({
    total: 2,
    revisados: 1,
    faltantes: ['references/guia.md'],
    completo: false,
    siguientePendiente: 'references/guia.md',
  });
  expect(puedeAprobarPropuesta(propuestaEjemplo, ['SKILL.md'], true).ok).toBe(false);

  const completo = progresoRevisionArchivos(propuestaEjemplo, ['SKILL.md', 'references/guia.md']);
  expect(completo.completo).toBe(true);
  expect(completo.siguientePendiente).toBeNull();
  expect(puedeAprobarPropuesta(propuestaEjemplo, ['SKILL.md', 'references/guia.md'], false).ok).toBe(false);
  expect(puedeAprobarPropuesta(propuestaEjemplo, ['SKILL.md', 'references/guia.md'], true).ok).toBe(true);
});

test('resuelve proyecto destino y valida identificadores y contratos IPC', () => {
  const lista = [
    { id: 'proy-1', nombre: 'Uno' },
    { id: 'proy-2', nombre: 'Dos' },
  ];
  expect(resolverProyectoDestino([], null, null)).toBeNull();
  expect(resolverProyectoDestino(lista, 'proy-2', null)?.id).toBe('proy-2');
  expect(resolverProyectoDestino(lista, 'proy-2', 'proy-1')?.id).toBe('proy-1');
  expect(resolverProyectoDestino(lista, null, 'inexistente')?.id).toBe('proy-1');

  expect(validarProyectoIdCliente('proy-alpha_1')).toBe('proy-alpha_1');
  for (const malo of ['', '..', '.claude', 'a/b', 'proy con espacio']) {
    expect(() => validarProyectoIdCliente(malo)).toThrow();
  }

  expect(validarPropuestaInstalacion(propuestaEjemplo).archivos).toHaveLength(2);
  expect(() => validarPropuestaInstalacion({ ...propuestaEjemplo, commitSha: 'main' })).toThrow();
  expect(() => validarPropuestaInstalacion({ ...propuestaEjemplo, archivos: [] })).toThrow();

  expect(validarElementoInstalado(elementoInstaladoEjemplo).id).toBe('skills/development/rust-expert');
  expect(validarRespuestaInstalados(respuestaInstaladosEjemplo).total).toBe(1);
  expect(validarDetalleInstalado(detalleInstaladoEjemplo).archivos[0].integro).toBe(true);
  expect(() => validarDetalleInstalado({ proyectoId: 'proy-1' })).toThrow();
});

test('servicio de instalación es diferido y delega acciones de preparar, aprobar, listar y quitar', async () => {
  const llamadas: [string, Record<string, unknown>][] = [];
  const servicio = crearServicioInstalacion({
    invocar: async (accion, datos) => {
      llamadas.push([accion, datos]);
      if (accion === 'preparar_instalacion') return propuestaEjemplo;
      if (accion === 'aprobar_instalacion') return elementoInstaladoEjemplo;
      if (accion === 'descartar_propuesta') return { version: 1, descartada: true };
      if (accion === 'listar_instalados') return respuestaInstaladosEjemplo;
      if (accion === 'detalle_instalado') return detalleInstaladoEjemplo;
      if (accion === 'quitar_instalado') return { version: 1, quitado: true, id: elementoInstaladoEjemplo.id };
      throw new Error('acción inesperada');
    },
  });

  expect(llamadas).toHaveLength(0);

  const prop = await servicio.prepararInstalacion('proy-alpha', elementoInstaladoEjemplo.id, {
    proyectoNombre: 'Proyecto Alpha',
    forzarCatalogo: true,
  });
  expect(prop.commitSha).toBe(COMMIT_A);
  expect(llamadas[0]).toEqual([
    'preparar_instalacion',
    {
      proyectoId: 'proy-alpha',
      id: elementoInstaladoEjemplo.id,
      forzarCatalogo: true,
      proyectoNombre: 'Proyecto Alpha',
    },
  ]);

  await expect(
    servicio.aprobarInstalacion({
      proyectoId: 'proy-alpha',
      propuestaId: prop.propuestaId,
      commitSha: prop.commitSha,
      sha256Total: prop.sha256Total,
      archivosRevisados: ['SKILL.md', 'references/guia.md'],
      aceptoPrecaucion: true,
      aprobado: false,
    }),
  ).rejects.toThrow('aprobación explícita');

  const inst = await servicio.aprobarInstalacion({
    proyectoId: 'proy-alpha',
    propuestaId: prop.propuestaId,
    commitSha: prop.commitSha,
    sha256Total: prop.sha256Total,
    archivosRevisados: ['SKILL.md', 'references/guia.md'],
    aceptoPrecaucion: true,
    aprobado: true,
  });
  expect(inst.sha256Total).toBe(SHA_TOTAL);
  expect(llamadas[1][0]).toBe('aprobar_instalacion');

  expect(await servicio.descartarPropuesta(prop.propuestaId)).toBe(true);
  expect((await servicio.listarInstalados('proy-alpha', { tipo: 'skills', texto: 'rust' })).total).toBe(1);
  expect((await servicio.obtenerDetalleInstalado('proy-alpha', inst.id)).archivos[0].integro).toBe(true);
  expect(await servicio.quitarInstalado('proy-alpha', inst.id)).toBe(true);
});

test('componentes L3 son Svelte 5 válidos, sin HTML inseguro, solo con tokens y menores de 400 líneas', async () => {
  const archivos = [
    './Skills.svelte',
    './AccionInstalacionDetalle.svelte',
    './ModalAprobacionInstalacion.svelte',
    './DetalleInstalado.svelte',
    './InstaladosBiblioteca.svelte',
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
});
