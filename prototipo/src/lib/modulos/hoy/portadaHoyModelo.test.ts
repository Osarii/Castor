import { expect, test } from 'bun:test';
import type { EstadoFaseHoy, ObjetivoResumido, PortadaHoy, ResumenCuotaCuenta } from '$lib/servicios/planVivo';
import type { TarjetaProyectoHoy } from './hoySimpleModelo';
import {
  accionPendiente, candidatosHoy, clavePortada, conAtencion, cuentaFases, DURACION_ARMADO, estadoFila, etiquetaAccion, filasVisibles, FILAS_HOY, gruposCuota, ladosProyecto, ladosReposo,
  notaCuota, vigasProyecto,
} from './portadaHoyModelo';

const fases = (...estados: EstadoFaseHoy[]) => estados.map((estado, i) => ({ id: `fase-${i + 1}`, titulo: `Fase ${i + 1}`, estado }));
const objetivo = (datos: Partial<ObjetivoResumido>): ObjetivoResumido => ({ id: 'o', titulo: 'Libros', estado: 'trabajando', fases: [], acciones: [], ...datos });

test('la figura tiene un lado por fase y sigue siendo un polígono con una o dos', () => {
  expect(ladosProyecto(fases('verificada', 'en_curso', 'pendiente'))).toEqual(['lista', 'curso', 'pendiente']);
  expect(ladosProyecto(fases('atencion'))).toEqual(Array(6).fill('atencion'));
  expect(ladosProyecto(fases('verificada', 'en_curso'))).toEqual(['lista', 'lista', 'curso', 'curso']);
  expect(ladosProyecto([])).toEqual(Array(6).fill('pendiente'));
  expect(ladosProyecto(fases('verificada', 'descartada', 'en_curso', 'pendiente'))).toHaveLength(3);
});

test('un plan largo agrupa fases sin esconder la que falla', () => {
  const estados = Array<EstadoFaseHoy>(30).fill('verificada');
  estados[13] = 'atencion';
  const lados = ladosProyecto(fases(...estados));
  expect(lados).toHaveLength(12);
  expect(lados.filter(t => t === 'atencion')).toHaveLength(1);
});

test('en reposo llena la parte terminada', () => {
  expect(ladosReposo(3, 6).filter(t => t === 'lista')).toHaveLength(3);
  expect(ladosReposo(0, 0)).toEqual(Array(6).fill('pendiente'));
});

test('las vigas llegan escalonadas y solo late la fase en curso', () => {
  const lados = ladosProyecto(fases('verificada', 'en_curso', 'pendiente'));
  const quieta = vigasProyecto(lados, null);
  expect(quieta.every(v => v.alfa === 1)).toBe(true);
  expect(vigasProyecto(lados, 0).every(v => v.alfa === 0)).toBe(true);
  const mitad = vigasProyecto(lados, DURACION_ARMADO / 2);
  expect(mitad[0].alfa).toBeGreaterThan(mitad[2].alfa);
  const latiendo = vigasProyecto(lados, 1200);
  expect(latiendo[0].puntos).toEqual(quieta[0].puntos);
  expect(latiendo[1].puntos).not.toEqual(quieta[1].puntos);
});

test('parpadea solo la fase que falló, o la figura entera cuando falló el cierre', () => {
  const lados = ladosProyecto(fases('verificada', 'atencion', 'pendiente'));
  const alfas = (ms: number | null, todas = false) => vigasProyecto(lados, ms, false, todas).map(v => v.alfa);
  expect(alfas(1200)).toEqual([1, expect.closeTo(.4), 1]);
  expect(alfas(2400)).toEqual([1, 1, 1]);
  expect(alfas(1200, true)).toEqual([expect.closeTo(.4), expect.closeTo(.4), expect.closeTo(.4)]);
  expect(alfas(null, true)).toEqual([1, 1, 1]);
});

test('pide la portada con un objetivo por proyecto y marca lo que lleva días quieto', () => {
  const dia = 86_400_000;
  const tarjeta = (id: string, categoria: string, fecha?: number) => ({ tarea: { id }, categoria, fecha }) as unknown as TarjetaProyectoHoy;
  expect(candidatosHoy([tarjeta('a', 'fallo', 9 * dia), tarjeta('b', 'fallo', 2 * dia), tarjeta('c', 'en_curso', dia), { categoria: 'sin_fases' } as TarjetaProyectoHoy], 10 * dia))
    .toEqual([{ objetivo: 'a', antiguo: false }, { objetivo: 'b', antiguo: true }, { objetivo: 'c', antiguo: false }]);
});

test('solo ofrece continuar lo que el motor admite y avisa del gasto', () => {
  const p = objetivo({ estado: 'atencion', acciones: [{ accion: 'cancelar_fase', fase: 'fase-1', usa_cuota: false }, { accion: 'continuar', fase: 'fase-2', usa_cuota: true }] });
  const accion = accionPendiente(p)!;
  expect(accion.fase).toBe('fase-2');
  expect(etiquetaAccion(accion)).toBe('Continuar');
  expect(notaCuota(accion)).toContain('usa cuota');
  expect(notaCuota({ accion: 'pausar', usa_cuota: false })).toBeUndefined();
  expect(accionPendiente(objetivo({ estado: 'atencion' }))).toBeUndefined();
});

test('cuenta la fase en juego o las terminadas y las explica al leerlas', () => {
  const lista = fases('verificada', 'verificada', 'en_curso', 'pendiente');
  expect(cuentaFases(objetivo({ fases: lista, fase_actual: 2 }))).toMatchObject({ texto: '3/4', lectura: 'Fase 3 de 4' });
  expect(cuentaFases(objetivo({ estado: 'pausado', fases: lista, fase_actual: 2 }))).toMatchObject({ texto: '2/4', lectura: '2 de 4 fases terminadas' });
});

test('cada fila dice su estado real', () => {
  const tarjeta = { razon: 'Sin fases registradas', categoria: 'sin_fases', necesitaDeVos: true } as const;
  expect(estadoFila(objetivo({ agente: 'Codex' }), tarjeta)).toEqual({ texto: 'Codex está trabajando', tono: 'curso' });
  expect(estadoFila(objetivo({ estado: 'atencion', aviso: { fase: 'fase-1', titulo: 'Las pruebas fallaron', detalle: '' } }), tarjeta))
    .toEqual({ texto: 'Las pruebas fallaron', tono: 'atencion' });
  expect(estadoFila(objetivo({ estado: 'en_espera', ahora: 'Esperando cuota de Codex' }), tarjeta).texto).toBe('Esperando cuota de Codex');
  expect(estadoFila(undefined, tarjeta).texto).toBe('Sin fases registradas');
});

test('un avance de la misma fase no vuelve a presentar la portada', () => {
  const portada = (ahora: string, fase_actual: number): PortadaHoy => ({ estado: 'trabajando', foco: objetivo({ ahora, fase_actual }), proyectos: [], listos: 0, reposo: '' });
  expect(clavePortada(portada('uno', 1))).toBe(clavePortada(portada('dos', 1)));
  expect(clavePortada(portada('uno', 1))).not.toBe(clavePortada(portada('uno', 2)));
});

test('la portada conserva la autorización del motor y la tarjeta en vivo', async () => {
  const leer = (archivo: string) => Bun.file(new URL(archivo, import.meta.url)).text();
  const boton = await leer('./BotonAccionHoy.svelte');
  expect(boton).toContain('servicioObjetivos.continuar(objetivo, true)');
  expect(boton).toContain('servicioObjetivos.reintentarFase(objetivo, accion.fase)');
  expect(boton).not.toMatch(/\$effect|onMount/);
  const hoy = await leer('./Hoy.svelte');
  expect(hoy).toContain('<TarjetaPlanVivo');
  expect(hoy).toContain('alVerFase=');
  for (const archivo of ['./PortadaHoy.svelte', './FiguraProyecto.svelte', './BotonAccionHoy.svelte']) {
    expect(await leer(archivo)).not.toMatch(/@keyframes|requestAnimationFrame|bordeBrillo|backdrop-filter|box-shadow/);
  }
});

test('con muchos proyectos deja seis, pero nunca esconde lo que urge', () => {
  const fila = (i: number, necesitaDeVos = false, categoria = 'terminado') => ({ i, necesitaDeVos, categoria });
  expect(filasVisibles(Array.from({ length: 20 }, (_, i) => fila(i)))).toHaveLength(FILAS_HOY);
  const mezcla = [...Array.from({ length: 10 }, (_, i) => fila(i)), fila(10, false, 'en_curso')];
  expect(filasVisibles(mezcla)[0].i).toBe(10);
  expect(filasVisibles(Array.from({ length: 9 }, (_, i) => fila(i, true)))).toHaveLength(9);
});

test('las cuotas se agrupan por agente y manda la ventana más gastada', () => {
  const cuenta = (proveedor: string, id: string, sesion: number | null, semana: number | null, vuelve = 0): ResumenCuotaCuenta => ({
    id: `${proveedor}:${id}`, proveedor, proveedor_nombre: proveedor, cuenta_id: id, cuenta_nombre: id, sesion_disponible: sesion, semana_disponible: semana,
    sesion_reinicio_unix: vuelve, sesion_reinicio_texto: vuelve ? `Vuelve a las ${vuelve}` : null, semana_reinicio_unix: vuelve, semana_reinicio_texto: vuelve ? `Vuelve el lunes · ${vuelve}` : null,
    tono: 'verde', sin_dato: sesion === null, motivo: sesion === null ? 'Iniciá sesión' : null,
  });
  const [codex, agy, claude] = gruposCuota([cuenta('codex', 'a', 82, 90), cuenta('codex', 'b', 0, 40, 9), cuenta('codex', 'c', 70, 0, 7), cuenta('agy', 'a', 99, 100), cuenta('claude', 'a', null, null)]);
  expect(codex.resumen).toBe('1 de 3 cuentas');
  expect(codex.nota).toBe('La próxima vuelve el lunes · 7');
  expect(codex.cuentas.map(c => c.disponible)).toEqual([82, 0, 0]);
  expect(agy).toMatchObject({ resumen: '99 %', nota: undefined });
  expect(claude).toMatchObject({ resumen: 'Sin dato', nota: 'Iniciá sesión' });
});

test('lo detenido hace días queda en la lista sin contar como algo que te necesita', () => {
  const ahora = 10 * 86_400_000;
  const tarjeta = (id: string, fecha: number) => ({ tarea: { id }, categoria: 'necesitan', necesitaDeVos: true, razon: '', fecha }) as unknown as TarjetaProyectoHoy;
  const resumidos = new Map(['a', 'b'].map(id => [id, objetivo({ id, estado: 'atencion' })]));
  const filas = conAtencion([tarjeta('a', ahora - 60_000), tarjeta('b', ahora - 5 * 86_400_000)], resumidos, ahora);
  expect(filas.map(f => f.necesitaDeVos)).toEqual([true, false]);
  expect(estadoFila(resumidos.get('b'), filas[1]).tono).toBeUndefined();
});
