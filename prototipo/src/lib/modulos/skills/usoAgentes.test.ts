import { expect, test } from 'bun:test';
import { parse } from 'svelte/compiler';
import { crearServicioInstalacion } from './instalacionServicio';
import {
  elementosConCamposIgnorados,
  etiquetaEstadoAgente,
  porcentajeContexto,
  validarEstadoUsoAgentes,
  type EstadoUsoAgentes,
} from './usoAgentesModelo';

const estadoEjemplo: EstadoUsoAgentes = {
  version: 1,
  proyectoId: 'proy-l4',
  carpetaAportes: '.quimera/aportes/biblioteca/',
  activo: true,
  totalActivos: 2,
  totalArchivosAportados: 3,
  bytesContexto: 1024,
  limiteContexto: 8192,
  conteos: { skills: 1, agents: 1, commands: 0 },
  elementos: [
    {
      id: 'skills/development/rust-expert',
      tipo: 'skills',
      name: 'Experto Rust',
      commitSha: '0123456789abcdef0123456789abcdef01234567',
      sha256Total: 'a'.repeat(64),
      rutasAportes: [
        '.quimera/aportes/biblioteca/skills/development/rust-expert/SKILL.md',
        '.quimera/aportes/biblioteca/skills/development/rust-expert/references/borrowing.md',
      ],
      camposIgnorados: [],
      integro: true,
    },
    {
      id: 'agents/team/frontend-dev',
      tipo: 'agents',
      name: 'Arquitecto UI',
      commitSha: '0123456789abcdef0123456789abcdef01234567',
      sha256Total: 'b'.repeat(64),
      rutasAportes: ['.quimera/aportes/biblioteca/agents/team/frontend-dev/frontend-dev.md'],
      camposIgnorados: ['tools', 'model'],
      integro: true,
    },
  ],
  problemasIntegridad: [],
  agentesSoportados: [
    {
      id: 'claude',
      nombre: 'Claude',
      estado: 'simulado_verificado',
      entrega: 'Archivos en .quimera/aportes/biblioteca/ y contexto del implementador.',
      restricciones: 'Nunca se envía al auditor; conserva permisos y modelo.',
      notaReal: 'Verificado con ejecutor simulado; falta prueba con agente real.',
    },
    {
      id: 'codex',
      nombre: 'Codex',
      estado: 'simulado_verificado',
      entrega: 'Archivos en .quimera/aportes/biblioteca/ y contexto del implementador.',
      restricciones: 'Mantiene --ignore-user-config y nunca toca ~/.codex.',
      notaReal: 'Verificado con ejecutor simulado; falta prueba con agente real.',
    },
    {
      id: 'antigravity',
      nombre: 'Gravity',
      estado: 'simulado_verificado',
      entrega: 'Archivos en .quimera/aportes/biblioteca/ y contexto del implementador.',
      restricciones: 'Conserva --sandbox y nunca toca ~/.gemini.',
      notaReal: 'Verificado con ejecutor simulado; falta prueba con agente real.',
    },
  ],
  reglas: [
    'Un agente del catálogo solo agrega instrucciones al implementador, nunca al auditor.',
    'Los campos tools y model del catálogo se ignoran.',
  ],
  pendientePruebaReal: true,
};

test('valida contrato de estado de uso en agentes y calcula métricas y campos ignorados', () => {
  const validado = validarEstadoUsoAgentes(estadoEjemplo);
  expect(validado.activo).toBe(true);
  expect(validado.agentesSoportados).toHaveLength(3);
  expect(validado.pendientePruebaReal).toBe(true);

  expect(porcentajeContexto(1024, 8192)).toBe(13);
  expect(porcentajeContexto(9999, 8192)).toBe(100);
  expect(porcentajeContexto(100, 0)).toBe(0);

  expect(etiquetaEstadoAgente('simulado_verificado')).toEqual({
    texto: 'Simulado verificado',
    clase: 'trabajando',
  });
  expect(etiquetaEstadoAgente('no_soportado')).toEqual({
    texto: 'No sirve',
    clase: 'error',
  });

  const ignorados = elementosConCamposIgnorados(validado);
  expect(ignorados).toHaveLength(1);
  expect(ignorados[0].camposIgnorados).toEqual(['tools', 'model']);

  expect(() => validarEstadoUsoAgentes(null)).toThrow();
  expect(() => validarEstadoUsoAgentes({ proyectoId: 'p1' })).toThrow();
});

test('servicio de instalación consulta estado_agentes de forma diferida', async () => {
  const llamadas: [string, Record<string, unknown>][] = [];
  const servicio = crearServicioInstalacion({
    invocar: async (accion, datos) => {
      llamadas.push([accion, datos]);
      if (accion === 'estado_agentes') return estadoEjemplo;
      throw new Error('acción inesperada');
    },
  });

  expect(llamadas).toHaveLength(0);
  const estado = await servicio.obtenerEstadoUsoAgentes('proy-l4');
  expect(estado.totalArchivosAportados).toBe(3);
  expect(llamadas).toEqual([['estado_agentes', { proyectoId: 'proy-l4' }]]);
  await expect(servicio.obtenerEstadoUsoAgentes('../malo')).rejects.toThrow();
});

test('UsoAgentesBiblioteca es Svelte 5 válido, accesible, solo con tokens y menor de 400 líneas', async () => {
  const codigo = await Bun.file(new URL('./UsoAgentesBiblioteca.svelte', import.meta.url)).text();
  expect(() => parse(codigo, { modern: true })).not.toThrow();
  expect(codigo).not.toContain('{@html');
  expect(codigo).not.toMatch(/setInterval|<img/);
  const estilo = codigo.match(/<style>([\s\S]*?)<\/style>/)?.[1] ?? '';
  expect(estilo).not.toMatch(/#[0-9a-fA-F]{3,8}\b|rgb\(|rgba\(|hsl\(/);
  expect(codigo.split('\n').length).toBeLessThan(400);
});
