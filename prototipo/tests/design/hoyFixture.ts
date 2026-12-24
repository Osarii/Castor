// Datos de ejemplo de Hoy: ?estado=trabaja|alerta|reposo&tema=dark|light&proyectos=N&carga=ms. Se carga antes que la app para que se crea en el escritorio.
import { mockIPC, mockWindows } from '@tauri-apps/api/mocks';
import type { ObjetivoPersistente } from '../../src/lib/modulos/persistente/contrato';
import type { AvanceFaseActiva, ObjetivoResumido, PortadaHoy, ResumenCuotaCuenta, ResumenObjetivoHoy } from '../../src/lib/servicios/planVivo';
import type { Proyecto } from '../../src/lib/tipos';

const consulta = new URLSearchParams(location.search);
export const estado = consulta.get('estado') ?? 'trabaja';
export const tema = consulta.get('tema') ?? 'dark';
const extra = Number(consulta.get('proyectos') ?? 0);
/** Respuestas que agrega cada ensayo. */
export const extras: Record<string, (datos?: Record<string, unknown>) => unknown> = {};
// La barra de abajo: ?barra=normal|agotada|motor|sin-dato
const barra = consulta.get('barra') ?? 'normal';
const usos: Record<string, [number, number]> = barra === 'agotada'
  ? { 'codex:a': [100, 40], 'codex:b': [100, 100], 'claude:a': [38, 20], 'agy:a': [12, 40] }
  : { 'codex:a': [18, 45], 'codex:b': [100, 60], 'claude:a': [38, 20], 'agy:a': [12, 40] };
const enHoras = (h: number) => Math.floor(Date.now() / 1000) + h * 3600;
if (barra !== 'sin-dato') Object.assign(extras, {
  estado_fiber: () => ({ conectado: barra !== 'motor' }),
  listar_consumo: () => ({ ilegibles: 0, filas: [{ run_id: 'r', objetivo_id: null, objetivo_titulo: null, fase: null, fecha: Date.now(), en_curso: false,
    recibos: [{ agent: 'codex', role: 'constructor', modelo: 'gpt', fecha_ms: Date.now(), uso: { entrada: 700_000, salida: 67_000, cache_lectura: 25_000_000 }, costo_api: { usd: 5.49, fecha_tarifa: '2026-11-27' } }] }] }),
  actividad_corrida: datos => ({ pasos: [], total: 0, ultimo_evento_ms: Date.now(), paso_vivo: { tipo: 'agente', inicio_ms: Date.now() - 60_000, agente: String(datos?.mision).startsWith('m0') ? 'agy' : 'codex', rol: 'constructor' } }),
  cuotas_cuentas: () => [['codex', 'a', 'Principal'], ['codex', 'b', 'Trabajo'], ['claude', 'a', 'Principal'], ['agy', 'a', 'Principal'], ['agy', 'sin', 'Personal']].map(([proveedor, id, nombre]) => ({ proveedor, id, nombre })),
  cuota_cuenta: datos => { const u = usos[`${datos?.proveedor}:${datos?.cuenta}`]; return { proveedor: datos?.proveedor, cuenta: datos?.cuenta, recibidoEn: Date.now(), motivo: null,
    datos: u ? { primary: { usedPercent: u[0], windowDurationMins: 300, resetsAt: enHoras(2) }, secondary: { usedPercent: u[1], windowDurationMins: 10080, resetsAt: enHoras(50) } } : null }; },
} satisfies typeof extras);
export const pedidos: { comando: string; accion?: string; datos?: unknown }[] = [];

type Fase = ObjetivoPersistente['tareas'][number]['estado'];
type Caso = { nombre: string; fases: Fase[]; pausado?: boolean };
const listas = (n: number) => Array<Fase>(n).fill('verificada');
const terminados: Caso[] = [
  { nombre: 'La última vigilia', fases: listas(6) }, { nombre: 'Quimera Play', fases: listas(5) },
  { nombre: 'Cénit', fases: [...listas(5), 'pendiente', 'pendiente'], pausado: true }, { nombre: 'Tutor de inglés', fases: listas(6) },
];
const activos: Record<string, Caso[]> = {
  trabaja: [{ nombre: 'Vigilia de libros', fases: [...listas(5), 'en_curso'] }, { nombre: 'Política CR', fases: [...listas(2), 'en_curso', 'pendiente', 'pendiente', 'pendiente'] }],
  alerta: [{ nombre: 'Política CR', fases: [...listas(2), 'fallida', 'pendiente', 'pendiente', 'pendiente'] }, { nombre: 'Vigilia de libros', fases: [...listas(5), 'auditoria_incompleta'] }],
  reposo: [],
};
const casos = [...(activos[estado] ?? activos.trabaja), ...terminados, ...Array.from({ length: extra }, (_, i): Caso => ({ nombre: `Proyecto ${i + 1}`, fases: listas(4) }))];
const titulos = ['Datos', 'Pantalla principal', 'Fichas de partidos', 'Búsqueda', 'Reproductor', 'Instaladores para Mac y Windows', 'Cierre'];

export const proyectosEjemplo = casos.map((c, i) => ({
  id: `p${i}`, nombre: c.nombre, iniciales: 'P', color: 'var(--pri)', estado: c.fases.every(f => f === 'verificada') ? 'listo' : 'curso', estadoTexto: 'En curso',
  subtitulo: '', x: 0, y: 0, resumen: { texto: '', pasos: 0, filas: [] }, etapas: [], tareas: [], dispositivo: '', repo: '', base_commit: '',
}) as unknown as Proyecto);

export const objetivosEjemplo = casos.map((c, i): ObjetivoPersistente => ({
  id: `o${i}`, titulo: c.nombre, estado: c.fases.every(f => f === 'verificada') ? 'verificado' : 'en_curso',
  politica: { modo: 'supervisado', intentos_por_agente: 2, intentos_totales: 3, sustituciones: 1, estancamiento: 2 },
  creado_en: new Date(Date.now() - (i + 1) * 3_600_000).toISOString(), pausado: !!c.pausado, cancelado: false, vencido: false,
  invocaciones_reservadas: 1, revision_plan: 1, avisos: [],
  tareas: c.fases.map((estado, f) => ({
    id: `fase-${f + 1}`, criterio: titulos[f], estado, intentos: 1, intentos_agente: 1, intentos_totales: 1, depende_de: [], revision_manual: false,
    archivos_aceptacion: [], agentes: ['agy'], motivo: '', mision: `m${i}-${f}`,
    plan_fase: { id: `fase-${f + 1}`, titulo: titulos[f], area: 'frontend', detalle: '', archivos: [], pasos: ['Preparar el empaquetado', 'Probar en Mac', 'Probar en Windows'] },
  })),
}));

const agente = (i: number) => i ? 'Codex' : 'Antigravity';
const resumidos = casos.map((c, i): ObjetivoResumido => {
  const mapa: Partial<Record<Fase, ObjetivoResumido['fases'][number]['estado']>> = { verificada: 'verificada', en_curso: 'en_curso', pendiente: 'pendiente' };
  const actual = c.fases.findIndex(f => f !== 'verificada');
  const fase = c.fases[actual];
  const detenida = fase === 'fallida' || fase === 'auditoria_incompleta';
  return {
    id: `o${i}`, titulo: c.nombre, estado: !fase ? 'terminado' : detenida ? 'atencion' : c.pausado ? 'pausado' : 'trabajando',
    fases: c.fases.map((estado, f) => ({ id: `fase-${f + 1}`, titulo: titulos[f], estado: mapa[estado] ?? 'atencion' })),
    fase_actual: fase ? actual : c.fases.length - 1,
    ...(fase === 'en_curso' ? { agente: agente(i), ahora: i ? 'Ordena las fuentes de cada ficha.' : 'Prepara el instalador de Windows. Las últimas 12 pruebas pasaron.' } : {}),
    ...(detenida ? { aviso: fase === 'fallida'
      ? { fase: `fase-${actual + 1}`, titulo: 'La fase se detuvo', detalle: 'Cancelaste esta fase. Podés continuarla cuando querás.' }
      : { fase: `fase-${actual + 1}`, titulo: 'La revisión quedó incompleta', detalle: 'Los cambios están listos. Falta que el revisor termine de leerlos.' } } : {}),
    acciones: fase === 'fallida' ? [{ accion: 'continuar', fase: `fase-${actual + 1}`, usa_cuota: true }]
      : detenida ? [{ accion: 'volver_a_auditar', fase: `fase-${actual + 1}`, usa_cuota: true }]
      : fase === 'en_curso' ? [{ accion: 'pausar', usa_cuota: false }, { accion: 'cancelar_fase', fase: `fase-${actual + 1}`, usa_cuota: false }] : [],
  };
});

export const portada: PortadaHoy = {
  estado: estado === 'alerta' ? 'te_necesita' : estado === 'reposo' ? 'reposo' : 'trabajando',
  foco: estado === 'reposo' ? undefined : { ...resumidos[0], archivos_cambiados: 12 },
  proyectos: resumidos, listos: resumidos.filter(r => r.estado === 'terminado').length,
  reposo: 'Hay un proyecto en pausa. Lo podés retomar cuando querás.',
};
const resumenes = resumidos.map((r, i): ResumenObjetivoHoy => ({
  objetivo_id: r.id, proyecto_id: `p${i}`, fase_id: `fase-${r.fase_actual! + 1}`, fase_indice: r.fase_actual, total_fases: r.fases.length,
  categoria: r.estado === 'terminado' ? 'terminado' : r.estado === 'atencion' ? 'fallo' : r.estado === 'pausado' ? 'pausado' : 'en_curso',
  etiqueta_estado: r.estado, razon: r.aviso?.detalle ?? `${r.fases.length} fases`,
  accion: r.estado === 'terminado' ? 'Ver recorrido' : r.estado === 'pausado' ? 'Reanudar' : r.acciones[0]?.accion === 'volver_a_auditar' ? 'Volver a auditar' : 'Ir a la fase',
  necesita_de_vos: r.estado === 'atencion' || r.estado === 'pausado', terminado: r.estado === 'terminado',
}));
const avances = resumidos.flatMap((r, i): AvanceFaseActiva[] => r.estado !== 'trabajando' ? [] : [{
  objetivo_id: r.id, objetivo_titulo: r.titulo, proyecto_id: `p${i}`, tarea_id: `fase-${r.fase_actual! + 1}`, fase_indice: r.fase_actual!, total_fases: r.fases.length,
  fase_titulo: titulos[r.fase_actual!], mision_id: `m${i}-${r.fase_actual}`, agente_constructor: i ? 'codex' : 'agy', agente_revisor: i ? 'claude' : 'codex',
  avance: { tiene_reporte: true, paso_actual: 1, pasos_hechos: 1, total_pasos: 3, supuestos: [], pruebas_pasadas: 12, pasos: [
    { indice: 0, texto: 'Preparar el empaquetado', estado: 'hecho', evidencia: ['12 pruebas'] },
    { indice: 1, texto: 'Probar en Mac', estado: 'en_curso' }, { indice: 2, texto: 'Probar en Windows', estado: 'pendiente' }] },
  ahora: { frase: r.ahora!, estado: 'construyendo', ultimos_eventos: [{ texto: 'Pasaron 12 pruebas', cantidad: 1, fallo: false }] },
}]);
const cuota = (proveedor: string, nombre: string, cuenta: string, disponible: number | null, vuelve?: string): ResumenCuotaCuenta => ({
  id: `${proveedor}:${cuenta}`, proveedor, proveedor_nombre: nombre, cuenta_id: cuenta, cuenta_nombre: cuenta, sesion_disponible: disponible,
  sesion_reinicio_texto: vuelve ?? null, sesion_reinicio_unix: vuelve ? Math.floor(Date.now() / 1000) + 3600 : null, semana_disponible: disponible === null ? null : 60,
  tono: disponible === null ? 'neutro' : disponible < 15 ? 'rojo' : 'verde', sin_dato: disponible === null, motivo: disponible === null ? 'Iniciá sesión para verla' : null,
});
const cuotas = [cuota('codex', 'Codex', 'Principal', 82, 'Vuelve a las 03:10'), cuota('codex', 'Codex', 'Segunda', 82), cuota('codex', 'Codex', 'Tercera', 0, 'Vuelve a las 00:39'),
  cuota('codex', 'Codex', 'Cuarta', 0, 'Vuelve a las 02:00'), cuota('agy', 'Gravity', 'Principal', 99, 'Vuelve a las 04:20'), cuota('claude', 'Claude', 'Principal', null)];

localStorage.setItem('castor-theme', tema);
mockWindows('main');
mockIPC((comando, args) => {
  const datos = args as Record<string, unknown> | undefined;
  switch (comando) {
    case 'portada_hoy': return new Promise(listo => setTimeout(() => listo(structuredClone(portada)), Number(consulta.get('carga') ?? 0)));
    case 'resumen_hoy_proyectos': return resumenes;
    case 'avance_fases_en_curso': return avances;
    case 'cuotas_resumen_hoy': return cuotas;
    case 'escritorio_tray': return null;
    case 'objetivos':
      if (datos?.accion === 'listar') return objetivosEjemplo;
      if (datos?.accion === 'listar_si_cambio') return { version: '1', objetivos: objetivosEjemplo };
      if (datos?.accion === 'historial') return [];
      pedidos.push({ comando, accion: String(datos?.accion), datos: datos?.datos });
      if (datos?.accion === 'pausar' || datos?.accion === 'continuar' || String(datos?.accion).endsWith('_fase')) return objetivosEjemplo[0];
      throw new Error('Operación fuera del ensayo');
    default:
      if (extras[comando]) return extras[comando](datos);
      throw new Error(`Operación fuera del ensayo: ${comando}`);
  }
}, { shouldMockEvents: true });
Object.assign(window, { pedidos });
