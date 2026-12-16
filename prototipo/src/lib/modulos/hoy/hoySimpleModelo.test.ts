import { expect, test } from 'bun:test';
import type { TareaVisible } from '$lib/estado';
import type { TareaObjetivo } from '$lib/modulos/persistente/contrato';
import type { AvanceFaseActiva, ResumenCuotaCuenta, ResumenObjetivoHoy } from '$lib/servicios/planVivo';
import type { CuotaCuenta } from '$lib/shell/cuotaEstadoModelo';
import type { Proyecto } from '$lib/tipos';
import {
  cuotasTarjetasHoy,
  encabezadoSimpleHoy,
  RAZON_SIN_DATO_HOY,
  tarjetasProyectosHoy,
  textoConsumoLineaHoy,
  tonoCuotaSimple,
} from './hoySimpleModelo';

const ahora = +new Date(2026, 11, 16, 16, 0);

function proyecto(id: string, nombre: string): Proyecto {
  return { id, nombre } as Proyecto;
}

function fase(n: number, estado: TareaObjetivo['estado'], extra: Partial<TareaObjetivo> = {}): TareaObjetivo {
  return { id: `fase-${n}`, estado, motivo: '', agentes: ['codex'], ...extra } as TareaObjetivo;
}

function tarea(
  id: string,
  p: Proyecto,
  fases: TareaObjetivo[],
  estado: TareaVisible['estado'] = 'trabajando',
  creadoEn = new Date(ahora).toISOString(),
  extra = {},
): TareaVisible {
  return {
    id,
    titulo: `Objetivo ${id}`,
    proyecto: p,
    estado,
    objetivo: { id, titulo: `Objetivo ${id}`, creado_en: creadoEn, tareas: fases, ...extra },
  } as TareaVisible;
}

test('encabezadoSimpleHoy muestra fase activa con brillo o reposo con proyectos que necesitan de vos', () => {
  const p = proyecto('p1', 'La última vigilia');
  const activa = tarea('t1', p, [
    fase(1, 'verificada'), fase(2, 'verificada'), fase(3, 'verificada'),
    fase(4, 'verificada'), fase(5, 'verificada'), fase(6, 'verificada'),
    fase(7, 'en_curso'),
  ]);
  const avances = new Map<string, AvanceFaseActiva>([
    ['t1:fase-7', {
      objetivo_id: 't1', objetivo_titulo: 'Obj', proyecto_id: 'p1', tarea_id: 'fase-7',
      fase_indice: 6, total_fases: 7, fase_titulo: 'Cierre', agente_constructor: 'codex', agente_revisor: 'claude',
      avance: { tiene_reporte: true, paso_actual: 1, pasos_hechos: 1, total_pasos: 3, pasos: [], supuestos: [] },
      ahora: { frase: 'Corriendo pruebas.', estado: 'construyendo' },
    }],
  ]);

  expect(encabezadoSimpleHoy([activa], avances, 0, true)).toEqual({
    orbe: 'escribiendo',
    linea: 'Codex construye La última vigilia · fase 7',
    vivo: true,
  });

  expect(encabezadoSimpleHoy([], new Map(), 5, true)).toEqual({
    orbe: 'esperando',
    linea: 'Todo en reposo · 5 proyectos necesitan de vos',
    vivo: false,
  });

  expect(encabezadoSimpleHoy([], new Map(), 1, true)).toEqual({
    orbe: 'esperando',
    linea: 'Todo en reposo · 1 proyecto necesita de vos',
    vivo: false,
  });

  expect(encabezadoSimpleHoy([], new Map(), 0, true)).toEqual({
    orbe: 'reposo',
    linea: 'Todo en reposo',
    vivo: false,
  });
});

test('tarjetasProyectosHoy ordena primero los que necesitan de vos y usa la razón y acción de Rust', () => {
  const pOk = proyecto('p-ok', 'Reciente listo');
  const pFallo = proyecto('p-fallo', 'Con fallo');
  const pAud = proyecto('p-aud', 'Auditoría');
  const pPausa = proyecto('p-pausa', 'Pausado');
  const pSin = proyecto('p-sin', 'Sin fases');

  const tOk = tarea('o-ok', pOk, [fase(1, 'verificada', { integrada_en: 'deadbeef' })], 'hecha', new Date(ahora - 60_000).toISOString());
  const tFallo = tarea('o-fallo', pFallo, [fase(1, 'fallida')], 'error', new Date(ahora - 300_000).toISOString());
  const tAud = tarea('o-aud', pAud, [fase(1, 'auditoria_incompleta')], 'necesita', new Date(ahora - 400_000).toISOString());
  const tPausa = tarea('o-pausa', pPausa, [fase(1, 'pendiente')], 'dormida', new Date(ahora - 200_000).toISOString(), { pausado: true });

  const resumenes = new Map<string, ResumenObjetivoHoy>([
    ['o-ok', {
      objetivo_id: 'o-ok', proyecto_id: 'p-ok', fase_id: 'fase-1', fase_indice: 0, total_fases: 1,
      categoria: 'terminado', etiqueta_estado: 'Terminado', razon: '1 fase integrada',
      accion: 'Ver recorrido', necesita_de_vos: false, terminado: true,
    }],
    ['o-fallo', {
      objetivo_id: 'o-fallo', proyecto_id: 'p-fallo', fase_id: 'fase-1', fase_indice: 0, total_fases: 1,
      categoria: 'fallo', etiqueta_estado: 'Falló', razon: 'Fallaron 3 pruebas en la fase',
      accion: 'Ir a la fase', necesita_de_vos: true, terminado: false,
    }],
    ['o-aud', {
      objetivo_id: 'o-aud', proyecto_id: 'p-aud', fase_id: 'fase-1', fase_indice: 0, total_fases: 1,
      categoria: 'fallo', etiqueta_estado: 'Auditoría incompleta', razon: 'Auditoría incompleta: el cambio es demasiado grande',
      accion: 'Volver a auditar', necesita_de_vos: true, terminado: false,
    }],
    ['o-pausa', {
      objetivo_id: 'o-pausa', proyecto_id: 'p-pausa', fase_id: 'fase-1', fase_indice: 0, total_fases: 1,
      categoria: 'pausado', etiqueta_estado: 'Pausado', razon: 'Pausado en la fase 1 de 1',
      accion: 'Reanudar', necesita_de_vos: true, terminado: false,
    }],
  ]);

  const tarjetas = tarjetasProyectosHoy(
    [pSin, pOk, pPausa, pAud, pFallo],
    [tOk, tFallo, tAud, tPausa],
    {},
    {},
    resumenes,
  );

  // Primero los que necesitan de vos (fallos antes que pausados), después los demás por actividad reciente
  expect(tarjetas.map(t => t.proyecto.id)).toEqual(['p-fallo', 'p-aud', 'p-pausa', 'p-ok', 'p-sin']);
  expect(tarjetas.map(t => [t.estadoPastilla, t.accion])).toEqual([
    ['fallida', 'Ir a la fase'],
    ['fallida', 'Volver a auditar'],
    ['pausado', 'Reanudar'],
    ['terminado', 'Ver recorrido'],
    ['sin_fases_todavia', 'Abrir'],
  ]);
  expect(tarjetas[0].razon).toBe('Fallaron 3 pruebas en la fase');
  expect(tarjetas[4].razon).toBe('Sin fases registradas');
});

test('tarjetasProyectosHoy usa el respaldo claro si Rust aún no devolvió detalle', () => {
  const p = proyecto('p1', 'Fallido sin dato');
  const t = tarea('o1', p, [fase(1, 'fallida')], 'error');
  const tarjetas = tarjetasProyectosHoy([p], [t], {}, {}, new Map());
  expect(tarjetas[0].razon).toBe(RAZON_SIN_DATO_HOY);
  expect(tarjetas[0].razon).not.toContain('No se pudo completar este paso');
});

test('textoConsumoLineaHoy formatea el consumo del día con dos decimales', () => {
  const uso = {
    listado: {
      filas: [{
        proyecto_id: 'p1',
        proyecto: 'Demo',
        recibos: [{
          fecha_ms: ahora - 10_000,
          agente: 'codex',
          modelo: 'gpt-5',
          costo_api: { usd: 7.4239, fuente: 'estimada' },
        }],
      }],
      ilegibles: 0,
    },
    precios: {},
  } as unknown as Parameters<typeof textoConsumoLineaHoy>[0];

  expect(textoConsumoLineaHoy(uso, ahora)).toBe('hoy ≈ USD 7,42');
  expect(textoConsumoLineaHoy(undefined, ahora)).toBeNull();
});

test('cuotasTarjetasHoy respeta tonos rojo (<15%), ámbar (<40%) y verde (>=40%) y prioriza datos de Rust', () => {
  expect(tonoCuotaSimple(null)).toBe('neutro');
  expect(tonoCuotaSimple(0)).toBe('rojo');
  expect(tonoCuotaSimple(14)).toBe('rojo');
  expect(tonoCuotaSimple(15)).toBe('ambar');
  expect(tonoCuotaSimple(39)).toBe('ambar');
  expect(tonoCuotaSimple(40)).toBe('verde');
  expect(tonoCuotaSimple(100)).toBe('verde');

  const desdeRust: ResumenCuotaCuenta[] = [{
    id: 'codex:predeterminada',
    proveedor: 'codex',
    proveedor_nombre: 'Codex',
    cuenta_id: 'predeterminada',
    cuenta_nombre: 'Predeterminada',
    sesion_disponible: 12,
    sesion_reinicio_unix: Math.floor((ahora + 3600_000) / 1000),
    sesion_reinicio_texto: 'Vuelve a las 17:00',
    semana_disponible: 64,
    tono: 'rojo',
    sin_dato: false,
  }];
  expect(cuotasTarjetasHoy(desdeRust, new Map(), ahora)).toEqual(desdeRust);

  const respaldo = new Map<string, CuotaCuenta>([
    ['agy:predeterminada', {
      proveedor: 'agy',
      nombre: 'Predeterminada',
      lectura: {
        proveedor: 'agy',
        cuenta: 'predeterminada',
        recibidoEn: ahora,
        motivo: null,
        datos: {
          primary: { usedPercent: 100, windowDurationMins: 300, resetsAt: Math.floor((ahora + 3600_000) / 1000) },
          secondary: { usedPercent: 30, windowDurationMins: 10080, resetsAt: Math.floor((ahora + 86_400_000) / 1000) },
        },
      },
    }],
  ]);
  const mapeado = cuotasTarjetasHoy([], respaldo, ahora);
  expect(mapeado).toHaveLength(1);
  expect(mapeado[0].sesion_disponible).toBe(0);
  expect(mapeado[0].semana_disponible).toBe(70);
  expect(mapeado[0].tono).toBe('rojo');
});

test('Hoy.svelte y TarjetaPlanVivo.svelte no usan border glow ni secciones retiradas', async () => {
  const hoySrc = await Bun.file(new URL('./Hoy.svelte', import.meta.url)).text();
  const planSrc = await Bun.file(new URL('./TarjetaPlanVivo.svelte', import.meta.url)).text();
  const cuotasSrc = await Bun.file(new URL('./CuotasHoySimple.svelte', import.meta.url)).text();

  for (const src of [hoySrc, planSrc, cuotasSrc]) {
    expect(src).not.toMatch(/HazBorde|BotonBrillo|bordeBrillo/);
    expect(src).not.toMatch(/@keyframes\b|requestAnimationFrame\b/);
  }
  expect(hoySrc).not.toContain('cifras-encabezado');
  expect(hoySrc).not.toContain('Necesita de vos');
  expect(hoySrc).not.toContain('Tu día');
  expect(hoySrc).not.toContain('Verificadas hace poco');
  expect(hoySrc).not.toContain('Proyectos terminados');
  expect(hoySrc).not.toContain('<RecursosHoy');
  expect(hoySrc).not.toContain('<ProyectosHoy');
  expect(hoySrc).toContain('proyectosBento.filter(p => p.necesitaDeVos).length');
  expect(planSrc).not.toContain('Fase {indice + 1} de {total}');
  expect(planSrc).not.toContain('Puedes hacer otra pregunta');
});
