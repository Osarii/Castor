import { expect, test } from 'bun:test';
import { parse } from 'svelte/compiler';
import {
  PALABRA_CONFIRMACION_ACTIVAR,
  esTipoReforzado,
  etiquetaCategoriaBloqueada,
  etiquetaEstadoAgenteMcp,
  progresoArchivosReforzado,
  puedeAprobarInstalacionReforzada,
  puedeConfirmarActivacionReforzada,
  puedePrepararReforzado,
  validarDetalleReforzado,
  validarElementoReforzado,
  validarPropuestaReforzada,
  validarRespuestaReforzados,
  type AnalisisReforzado,
  type DetalleReforzado,
  type ElementoReforzado,
  type PropuestaReforzada,
  type RespuestaReforzados,
} from './reforzadoModelo';
import { crearServicioReforzado } from './reforzadoServicio';

const COMMIT_A = '0123456789abcdef0123456789abcdef01234567';
const SHA_A = 'a'.repeat(64);
const SHA_TOTAL = 'd'.repeat(64);

const analisisEjemplo: AnalisisReforzado = {
  servidoresMcp: [
    {
      nombre: 'docs',
      archivoOrigen: 'mcp.json',
      transporte: 'http',
      comando: null,
      args: [],
      url: 'https://mcp.docs.example/api',
      hostsConectados: ['mcp.docs.example'],
      variablesEntorno: ['DOCS_TOKEN'],
      cabeceras: ['Authorization'],
      riesgos: ['Se conecta por red externa (https) a mcp.docs.example.'],
      permitidoActivar: true,
      motivoBloqueo: null,
    },
  ],
  ejecuciones: [],
  conexiones: [
    {
      destino: 'mcp.docs.example',
      protocolo: 'https',
      motivo: "Servidor MCP 'docs' (mcp.json)",
    },
  ],
  variablesEntorno: ['DOCS_TOKEN'],
  componentesBloqueados: [
    {
      categoria: 'hooks',
      detalle: "Sección 'hooks' en plugin.json",
      motivo: 'Quimera nunca activa hooks, tampoco dentro de un plugin.',
    },
  ],
  archivosBloqueados: ['hooks/pre.json'],
  archivosGuiasSeguras: [],
  tieneContenidoActivable: true,
  motivoNoActivable: null,
  compatibilidadAgentes: [
    {
      id: 'claude',
      nombre: 'Claude',
      estado: 'compatible_aislado',
      aplicaMcp: true,
      aplicaGuiasTexto: false,
      motivo: 'Solo implementador dentro del aislamiento con --strict-mcp-config.',
    },
    {
      id: 'codex',
      nombre: 'Codex',
      estado: 'no_seguro_mcp',
      aplicaMcp: false,
      aplicaGuiasTexto: false,
      motivo: 'No se activan servidores MCP en Codex por seguridad.',
    },
    {
      id: 'antigravity',
      nombre: 'Gravity',
      estado: 'no_seguro_mcp',
      aplicaMcp: false,
      aplicaGuiasTexto: false,
      motivo: 'No se activan servidores MCP en Gravity por seguridad.',
    },
  ],
  avisos: ['Los hooks quedan bloqueados permanentemente.'],
};

const propuestaEjemplo: PropuestaReforzada = {
  version: 1,
  propuestaId: 'prop-ref-12345678',
  proyectoId: 'proy-l5',
  proyectoNombre: 'Proyecto L5',
  elementoId: 'plugins/bundles/suite',
  tipo: 'plugins',
  name: 'Suite Docs',
  path: 'bundles/suite',
  category: 'bundles',
  description: 'Plugin con MCP y hook bloqueado.',
  author: 'comunidad',
  repo: 'davila7/claude-code-templates',
  versionElemento: '1.0.0',
  license: 'MIT',
  skillspector: { score: 75, severity: 'medium', recommendation: 'CAUTION', issueCount: 1 },
  requiereConfirmarPrecaucion: true,
  fuenteRepo: 'davila7/claude-code-templates',
  commitSha: COMMIT_A,
  commitFecha: '2026-12-01T12:00:00Z',
  sha256Total: SHA_TOTAL,
  bytesTotales: 120,
  creadaEn: 1_796_032_800,
  esActualizacion: false,
  hayCambios: true,
  commitAnterior: null,
  sha256Anterior: null,
  archivos: [
    {
      nombre: 'plugin.json',
      rutaRelativa: 'plugin.json',
      rutaRepo: 'cli-tool/components/plugins/bundles/suite/.claude-plugin/plugin.json',
      sha256: SHA_A,
      bytes: 60,
      contenido: '{"name":"suite"}',
      estadoCambio: 'nuevo',
    },
    {
      nombre: 'mcp.json',
      rutaRelativa: 'mcp.json',
      rutaRepo: 'cli-tool/components/plugins/bundles/suite/.mcp.json',
      sha256: SHA_A,
      bytes: 60,
      contenido: '{"mcpServers":{}}',
      estadoCambio: 'nuevo',
    },
  ],
  archivosEliminados: [],
  analisis: analisisEjemplo,
};

const elementoApagado: ElementoReforzado = {
  id: 'plugins/bundles/suite',
  tipo: 'plugins',
  name: 'Suite Docs',
  path: 'bundles/suite',
  category: 'bundles',
  description: 'Plugin con MCP y hook bloqueado.',
  author: 'comunidad',
  repo: 'davila7/claude-code-templates',
  version: '1.0.0',
  license: 'MIT',
  skillspector: { score: 75, severity: 'medium', recommendation: 'CAUTION', issueCount: 1 },
  fuenteRepo: 'davila7/claude-code-templates',
  commitSha: COMMIT_A,
  commitFecha: '2026-12-01T12:00:00Z',
  sha256Total: SHA_TOTAL,
  bytesTotales: 120,
  instaladoEn: 1_796_032_800,
  actualizadoEn: 1_796_032_800,
  activo: false,
  dobleConfirmacion: false,
  activadoEn: null,
  archivos: [
    {
      nombre: 'plugin.json',
      rutaRelativa: 'plugin.json',
      rutaRepo: 'cli-tool/components/plugins/bundles/suite/.claude-plugin/plugin.json',
      sha256: SHA_A,
      bytes: 60,
    },
  ],
  analisis: analisisEjemplo,
};

test('aplica política L5: solo MCPs/plugins, bloquea hooks/ajustes/mods y DO_NOT_INSTALL', () => {
  expect(esTipoReforzado('mcps')).toBe(true);
  expect(esTipoReforzado('plugins')).toBe(true);
  for (const otro of ['skills', 'agents', 'commands', 'hooks', 'settings', 'mods'] as const) {
    expect(esTipoReforzado(otro)).toBe(false);
    expect(puedePrepararReforzado(otro, null).permitido).toBe(false);
  }
  expect(
    puedePrepararReforzado('mcps', {
      score: 10,
      severity: 'critical',
      recommendation: 'DO_NOT_INSTALL',
      issueCount: 3,
    }),
  ).toMatchObject({ permitido: false, bloqueado: true });

  expect(etiquetaEstadoAgenteMcp('compatible_aislado').clase).toBe('trabajando');
  expect(etiquetaEstadoAgenteMcp('no_seguro_mcp').clase).toBe('error');
  expect(etiquetaCategoriaBloqueada('hooks')).toBe('Hook bloqueado');
});

test('exige revisar todos los archivos, confirmar riesgos y completar segunda confirmación', () => {
  expect(progresoArchivosReforzado(propuestaEjemplo, ['plugin.json']).completo).toBe(false);
  expect(
    puedeAprobarInstalacionReforzada(propuestaEjemplo, ['plugin.json', 'mcp.json'], true, false).ok,
  ).toBe(false);
  expect(
    puedeAprobarInstalacionReforzada(propuestaEjemplo, ['plugin.json', 'mcp.json'], false, true).ok,
  ).toBe(false);
  expect(
    puedeAprobarInstalacionReforzada(propuestaEjemplo, ['plugin.json', 'mcp.json'], true, true).ok,
  ).toBe(true);

  expect(puedeConfirmarActivacionReforzada(elementoApagado, 1, true, false, false, '').ok).toBe(false);
  expect(puedeConfirmarActivacionReforzada(elementoApagado, 1, true, true, false, '').ok).toBe(true);
  expect(puedeConfirmarActivacionReforzada(elementoApagado, 2, true, true, false, PALABRA_CONFIRMACION_ACTIVAR).ok).toBe(false);
  expect(puedeConfirmarActivacionReforzada(elementoApagado, 2, true, true, true, 'otro').ok).toBe(false);
  expect(puedeConfirmarActivacionReforzada(elementoApagado, 2, true, true, true, 'activar').ok).toBe(true);

  const soloHooks: ElementoReforzado = {
    ...elementoApagado,
    analisis: { ...analisisEjemplo, tieneContenidoActivable: false, motivoNoActivable: 'Solo hooks.' },
  };
  expect(puedeConfirmarActivacionReforzada(soloHooks, 2, true, true, true, 'ACTIVAR').ok).toBe(false);
});

test('servicio reforzado es diferido, valida contratos IPC y exige doble confirmación', async () => {
  const llamadas: [string, Record<string, unknown>][] = [];
  const activado: ElementoReforzado = { ...elementoApagado, activo: true, dobleConfirmacion: true, activadoEn: 1_796_033_000 };
  const respuestaLista: RespuestaReforzados = {
    version: 1,
    proyectoId: 'proy-l5',
    proyectoNombre: 'Proyecto L5',
    ubicacion: 'datos-quimera/biblioteca/proyectos/abcdef123456',
    total: 1,
    totalActivos: 1,
    conteos: { mcps: 0, plugins: 1 },
    compatibilidadAgentes: analisisEjemplo.compatibilidadAgentes,
    elementos: [activado],
  };
  const detalle: DetalleReforzado = {
    version: 1,
    proyectoId: 'proy-l5',
    proyectoNombre: 'Proyecto L5',
    ubicacion: respuestaLista.ubicacion,
    elemento: activado,
    archivos: [
      {
        nombre: 'plugin.json',
        rutaRelativa: 'plugin.json',
        rutaRepo: 'cli-tool/components/plugins/bundles/suite/.claude-plugin/plugin.json',
        sha256: SHA_A,
        bytes: 16,
        contenido: '{"name":"suite"}',
        integro: true,
      },
    ],
  };

  const servicio = crearServicioReforzado({
    invocar: async (accion, datos) => {
      llamadas.push([accion, datos]);
      if (accion === 'preparar_reforzado') return propuestaEjemplo;
      if (accion === 'aprobar_reforzado') return elementoApagado;
      if (accion === 'activar_reforzado') return activado;
      if (accion === 'desactivar_reforzado') return elementoApagado;
      if (accion === 'listar_reforzados') return respuestaLista;
      if (accion === 'detalle_reforzado') return detalle;
      if (accion === 'quitar_reforzado') return { version: 1, quitado: true };
      if (accion === 'descartar_propuesta_reforzada') return { version: 1, descartada: true };
      throw new Error('acción inesperada');
    },
  });

  expect(llamadas).toHaveLength(0);
  expect(validarPropuestaReforzada(await servicio.prepararReforzado('proy-l5', elementoApagado.id)).archivos).toHaveLength(2);
  expect(
    validarElementoReforzado(
      await servicio.aprobarReforzado({
        proyectoId: 'proy-l5',
        propuestaId: propuestaEjemplo.propuestaId,
        commitSha: COMMIT_A,
        sha256Total: SHA_TOTAL,
        archivosRevisados: ['plugin.json', 'mcp.json'],
        aceptoPrecaucion: true,
        aceptoRiesgosEjecucionRed: true,
        aprobado: true,
      }),
    ).activo,
  ).toBe(false);

  await expect(
    servicio.activarReforzado({
      proyectoId: 'proy-l5',
      id: elementoApagado.id,
      commitSha: COMMIT_A,
      sha256Total: SHA_TOTAL,
      primeraConfirmacion: true,
      segundaConfirmacion: false,
      confirmacionTexto: 'ACTIVAR',
    }),
  ).rejects.toThrow('segunda confirmación');

  expect(
    (
      await servicio.activarReforzado({
        proyectoId: 'proy-l5',
        id: elementoApagado.id,
        commitSha: COMMIT_A,
        sha256Total: SHA_TOTAL,
        primeraConfirmacion: true,
        segundaConfirmacion: true,
        confirmacionTexto: 'ACTIVAR',
      })
    ).activo,
  ).toBe(true);
  expect((await servicio.desactivarReforzado('proy-l5', elementoApagado.id)).activo).toBe(false);
  expect(validarRespuestaReforzados(await servicio.listarReforzados('proy-l5')).totalActivos).toBe(1);
  expect(validarDetalleReforzado(await servicio.obtenerDetalleReforzado('proy-l5', elementoApagado.id)).archivos[0].integro).toBe(true);
  expect(await servicio.quitarReforzado('proy-l5', elementoApagado.id)).toBe(true);
  expect(await servicio.descartarPropuestaReforzada(propuestaEjemplo.propuestaId)).toBe(true);
});

test('componentes L5 son Svelte 5 válidos, sin HTML inseguro, solo con tokens y menores de 400 líneas', async () => {
  const archivos = [
    './Skills.svelte',
    './ResumenAnalisisReforzado.svelte',
    './AccionReforzadaDetalle.svelte',
    './ModalAprobacionReforzada.svelte',
    './ModalActivarReforzado.svelte',
    './DetalleReforzado.svelte',
    './ReforzadosBiblioteca.svelte',
    './UsoAgentesBiblioteca.svelte',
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
