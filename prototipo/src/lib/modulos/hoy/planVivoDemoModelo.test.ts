import { expect, test } from 'bun:test';
import type { AvanceFaseActiva } from '$lib/servicios/planVivo';
import {
  corridasDemoPlanVivo,
  esAvanceDemo,
  ID_OBJETIVO_DEMO_PLAN_VIVO,
} from './planVivoDemoModelo';

function avanceDemoEjemplo(): AvanceFaseActiva {
  return {
    objetivo_id: ID_OBJETIVO_DEMO_PLAN_VIVO,
    objetivo_titulo: 'La última vigilia',
    proyecto_id: 'demo-la-ultima-vigilia',
    tarea_id: 'fase-7',
    fase_indice: 6,
    total_fases: 7,
    fase_titulo: 'Modo historia',
    mision_id: 'demo-plan-vivo-mision',
    agente_constructor: 'codex',
    agente_revisor: 'claude',
    avance: {
      tiene_reporte: true,
      paso_actual: 2,
      pasos_hechos: 2,
      total_pasos: 4,
      pasos: [
        { indice: 0, texto: 'Crear capítulos', estado: 'hecho', evidencia: ['captura'] },
        { indice: 1, texto: 'Agregar pruebas', estado: 'hecho', evidencia: ['6 pruebas'] },
        { indice: 2, texto: 'Conectar mapa narrativo', estado: 'en_curso', evidencia: [] },
        { indice: 3, texto: 'Ajustar transiciones', estado: 'pendiente', evidencia: [] },
      ],
      supuestos: ['Dejé 5 capítulos base con guardado automático.'],
      pruebas_pasadas: 6,
      tiene_captura: true,
    },
    ahora: {
      frase: 'Conectar mapa narrativo. Una prueba falló y la está corrigiendo.',
      estado: 'reintentando',
      ultimos_eventos: [
        { texto: 'Falló 1 prueba', cantidad: 1, fallo: true },
        { texto: 'Reintento de corrección', cantidad: 1, fallo: false },
      ],
      resumen_repeticiones: '2 arranques · 1 reintento',
    },
  };
}

test('plan vivo demo nunca se activa cuando debug es false (release)', () => {
  const demo = avanceDemoEjemplo();
  expect(esAvanceDemo(demo, false)).toBe(false);
  expect(corridasDemoPlanVivo([demo], new Set(), 1_700_000_000_000, false)).toEqual([]);
});

test('plan vivo demo sintetiza la corrida en debug y evita duplicados', () => {
  const demo = avanceDemoEjemplo();
  expect(esAvanceDemo(demo, true)).toBe(true);

  const corridas = corridasDemoPlanVivo([demo], new Set(), 1_700_000_000_000, true);
  expect(corridas).toHaveLength(1);
  expect(corridas[0].tarea.proyecto.nombre).toBe('La última vigilia');
  expect(corridas[0].fase.id).toBe('fase-7');
  expect(corridas[0].fase.mision).toBe('demo-plan-vivo-mision');
  expect(corridas[0].indice).toBe(6);
  expect(corridas[0].total).toBe(7);

  // Si la clave ya existe en corridas reales, no se duplica.
  const sinDuplicado = corridasDemoPlanVivo([demo], new Set([corridas[0].clave]), 1_700_000_000_000, true);
  expect(sinDuplicado).toEqual([]);
});

test('todo el soporte de prueba del plan vivo queda tras __QUIMERA_DEBUG__ y debug_assertions', async () => {
  const demoSrc = await Bun.file(new URL('./planVivoDemoModelo.ts', import.meta.url)).text();
  const avancesSrc = await Bun.file(new URL('./avancesHoy.svelte.ts', import.meta.url)).text();
  const hoySrc = await Bun.file(new URL('./Hoy.svelte', import.meta.url)).text();
  const tarjetaSrc = await Bun.file(new URL('./TarjetaPlanVivo.svelte', import.meta.url)).text();
  const libRs = await Bun.file(new URL('../../../../src-tauri/src/lib.rs', import.meta.url)).text();
  const planVivoRs = await Bun.file(new URL('../../../../src-tauri/src/plan_vivo.rs', import.meta.url)).text();

  expect(demoSrc).toContain('__QUIMERA_DEBUG__');
  expect(avancesSrc).toContain('__QUIMERA_DEBUG__');
  expect(hoySrc).toContain('__QUIMERA_DEBUG__');
  expect(tarjetaSrc).toContain('__QUIMERA_DEBUG__');
  expect(libRs).toContain('#[cfg(debug_assertions)]\nmod plan_vivo_demo;');
  expect(planVivoRs).toContain('#[cfg(not(debug_assertions))]');
});
