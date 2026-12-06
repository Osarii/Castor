import { readdirSync } from 'node:fs';
import { homedir } from 'node:os';
import { basename, join } from 'node:path';
import type { Recibo } from '../../src/lib/servicios/consumo';
import { duracionEventos, nombreDelBanco, proyectosDelBanco, resumirRecibos } from '../../src/lib/servicios/banco/costoTiempoModelo';
import { entorno } from './entorno';

interface UsoIntento {
  mision: string;
  uso_observado?: { duracion_ms?: number; invocaciones_por_proveedor?: Record<string, number> } | null;
}
interface Tarea {
  entrada: { id: string; variantes?: { manifiesto?: { project?: { id?: string; repo?: string; name?: string } } }[] };
  estado: string;
  diagnostico?: string;
  motivo?: string;
  intentos?: number;
  mision?: string | null;
  historial_misiones?: string[];
  uso_intentos?: UsoIntento[];
}
interface Objetivo { id: string; titulo: string; tareas: Tarea[] }
interface Evento { tipo: string; fecha: string; documento: Objetivo | null }
interface Actividad { tipo: string; ts?: number; rol?: string; agente?: string; duracion_ms?: number }
interface Evidencia {
  run_id: string; project_id?: string; status?: string; reason?: string; receipts?: Recibo[];
  provider_invocations?: number;
  extra?: { huella_sistema?: { estado?: string; escrituras_bloqueadas_observadas?: number } };
}
interface Directo { proyecto: string; recibo: Recibo }

function entradas(dir: string) {
  try { return readdirSync(dir, { withFileTypes: true }); }
  catch (error) {
    if ((error as { code?: string }).code === 'ENOENT') return [];
    throw error;
  }
}
let ilegibles = 0;
async function leer<T>(ruta: string): Promise<T | undefined> {
  const archivo = Bun.file(ruta);
  if (!await archivo.exists()) return;
  try { return await archivo.json() as T; }
  catch { ilegibles++; }
}

async function cargar<T>(raiz: string, carpeta: string, clave: (id: string, dato: T) => string, mapa: Map<string, T>) {
  const dir = join(raiz, carpeta);
  for (const f of entradas(dir).filter(f => f.isFile() && f.name.endsWith('.json'))) {
    const dato = await leer<T>(join(dir, f.name));
    if (!dato || typeof dato !== 'object') continue;
    const id = clave(f.name, dato);
    if (!mapa.has(id)) mapa.set(id, dato);
  }
}

function runs(t: Tarea) {
  return [...new Set([...(t.historial_misiones ?? []), ...(t.uso_intentos ?? []).map(u => u.mision), ...(t.mision ? [t.mision] : [])])];
}

const casa = homedir();
const nocturno = join(casa, 'Documents/Quimera_noche');
const origenes = Bun.argv.slice(2);
const raices = origenes.length ? origenes : [join(casa, 'Library/Application Support/cr.castor.fde/fiber'),
  ...entradas(nocturno).filter(d => d.isDirectory() && d.name.startsWith('datos-')).map(d => join(nocturno, d.name))];
const objetivos = new Map<string, Objetivo>();
const archivados = new Map<string, Objetivo>();
const evidencias = new Map<string, Evidencia>();
const directos = new Map<string, Directo>();
const actividad = new Map<string, Actividad[]>();
const historia = new Map<string, { inicio?: string; fin?: string }>();
const corridasSimuladas = new Set<string>();

function esSimulado(objetivo: Objetivo) {
  if (!/\bprueba simulada\b/i.test(objetivo.titulo)) return false;
  for (const run of objetivo.tareas.flatMap(runs)) corridasSimuladas.add(run);
  return true;
}

for (const raiz of raices) {
  const archivo = await leer<{ objetivos: Objetivo[] }>(join(raiz, 'objetivos.json'));
  for (const objetivo of archivo?.objetivos ?? []) {
    if (esSimulado(objetivo)) continue;
    const previo = objetivos.get(objetivo.id);
    if (!previo) objetivos.set(objetivo.id, objetivo);
    else for (const t of objetivo.tareas) {
      const vigente = previo.tareas.find(x => x.entrada.id === t.entrada.id);
      if (!vigente) continue;
      vigente.historial_misiones = [...new Set([...runs(vigente), ...runs(t)])];
      const uso = new Map((vigente.uso_intentos ?? []).map(u => [u.mision, u]));
      for (const u of t.uso_intentos ?? []) if (!uso.get(u.mision)?.uso_observado) uso.set(u.mision, u);
      vigente.uso_intentos = [...uso.values()];
    }
  }
  for (const evento of await leer<Evento[]>(join(raiz, 'objetivos_eventos.json')) ?? []) {
    if (evento.documento?.id && !esSimulado(evento.documento)) {
      archivados.set(evento.documento.id, evento.documento);
    }
    for (const t of evento.documento?.tareas ?? []) {
      if (!t.mision) continue;
      const intervalo = historia.get(t.mision) ?? {};
      if (evento.tipo === 'intento_reservado' && t.estado === 'en_curso') intervalo.inicio ??= evento.fecha;
      if (['resultado_intento', 'resultado_recuperado'].includes(evento.tipo) && t.estado !== 'en_curso') intervalo.fin ??= evento.fecha;
      historia.set(t.mision, intervalo);
    }
  }
  const porId = (archivo: string, ev: Evidencia) => ev.run_id ?? archivo;
  await cargar(raiz, 'objetivos-resultados', porId, evidencias);
  await cargar(raiz, 'evidence', porId, evidencias);
  await cargar(raiz, 'consumo-directo', id => id, directos);
  const dir = join(raiz, 'objetivos-actividad');
  for (const f of entradas(dir).filter(f => f.isFile() && f.name.endsWith('.jsonl'))) {
    const id = f.name.slice(0, -6);
    const eventos: Actividad[] = [];
    for (const linea of (await Bun.file(join(dir, f.name)).text()).split('\n')) {
      if (!linea.trim()) continue;
      try { eventos.push(JSON.parse(linea)); } catch { ilegibles++; }
    }
    if (eventos.length > (actividad.get(id)?.length ?? 0)) actividad.set(id, eventos);
  }
}
for (const id of objetivos.keys()) archivados.delete(id);

function estado(tareas: Tarea[]) {
  if (!tareas.length) return 'sin dato';
  if (tareas.every(t => t.estado === 'verificada')) return 'VERIFIED';
  const razones = tareas.flatMap(t => t.mision ? [evidencias.get(t.mision)?.reason ?? '', t.motivo ?? ''] : [t.motivo ?? '']);
  if (tareas.some(t => t.estado === 'auditoria_incompleta') || razones.some(r => /AUDIT_INCOMPLETE|AUDIT_DIFF_TRUNCADO/.test(r))) return 'bloqueo técnico: auditoría incompleta';
  if (razones.some(r => /presupuesto|BUDGET/i.test(r))) return 'bloqueo técnico: presupuesto';
  if (razones.some(r => /STAGNATION|estancamiento/i.test(r))) return 'fallo: estancamiento';
  if (razones.some(r => /(?:TEST|PRUEBAS)S?_(?:FAILED|FAILURE|REGRESSION)|PRUEBA_ACEPTACION_NO_VERIFICADA/.test(r))) return 'fallo: pruebas';
  if (tareas.some(t => t.estado === 'fallida_auditoria') || razones.some(r => /AUDITOR_(?:REPAIR|BLOCK)|MAX_REPAIRS_EXCEEDED/.test(r))) return 'fallo: auditor';
  if (tareas.some(t => t.estado === 'fallida' || evidencias.get(t.mision ?? '')?.status === 'FAILED')) return 'fallo: otro';
  return [...new Set(tareas.map(t => t.estado))].join(', ');
}

const filas = [...objetivos.values(), ...archivados.values()].map(objetivo => {
  const corridas = objetivo.tareas.flatMap(t => runs(t).filter(id => !corridasSimuladas.has(id)).map(id => {
    const ev = evidencias.get(id);
    const uso = t.uso_intentos?.find(u => u.mision === id)?.uso_observado;
    const fechas = historia.get(id);
    const reloj = duracionEventos(fechas?.inicio, fechas?.fin);
    const duracion = reloj ?? uso?.duracion_ms ?? null;
    const eventos = actividad.get(id) ?? [];
    const recibos = ev?.receipts ?? eventos.filter(e => e.tipo === 'fin' && e.rol && e.agente)
      .map(e => ({ agent: e.agente!, role: e.rol! }));
    return {
      id, fase: t.entrada.id, estado: ev?.status ?? null, razon: ev?.reason ?? null,
      duracion_ms: duracion, fuente_duracion: reloj != null ? 'eventos del objetivo' : duracion == null ? null : 'ventana de recibos',
      ventana_recibos_ms: uso?.duracion_ms ?? null, huella_sistema: ev?.extra?.huella_sistema ?? null,
      eventos_actividad: eventos.length, ...resumirRecibos(recibos, ev?.provider_invocations, uso?.invocaciones_por_proveedor)
    };
  }));
  const proyectos = objetivo.tareas.flatMap(t => t.entrada.variantes ?? [])
    .flatMap(v => v.manifiesto?.project ? [v.manifiesto.project] : []);
  const nombres = [...new Set(proyectos.flatMap(p => p.name ? [p.name] : p.repo ? [basename(p.repo)] : []))];
  const proyecto = [objetivo.titulo, ...nombres].map(nombreDelBanco).find(Boolean) ?? null;
  return {
    id: objetivo.id, titulo: objetivo.titulo, proyecto, nombres, archivado: archivados.has(objetivo.id),
    proyecto_ids: [...new Set(proyectos.flatMap(p => p.id ? [p.id] : []))],
    estado: estado(objetivo.tareas), intentos: objetivo.tareas.every(t => t.intentos != null)
      ? objetivo.tareas.reduce((n, t) => n + (t.intentos ?? 0), 0) : null,
    corridas
  };
});

console.error(JSON.stringify(entorno(), null, 2));
console.log(JSON.stringify({
  raices: raices.map(r => r.replace(casa, '~')), ilegibles,
  objetivos: filas, proyectos_banco: proyectosDelBanco.map(nombre => ({ nombre, objetivos: filas.filter(f => f.proyecto === nombre).map(f => f.id) })),
  directos: [...directos.values()].filter(d => d.recibo).map(d => ({ proyecto: d.proyecto, ...resumirRecibos([d.recibo], 1) })),
  corridas_simuladas_excluidas: corridasSimuladas.size,
  evidencias_sin_objetivo: [...evidencias.keys()].filter(id => !corridasSimuladas.has(id) && !filas.some(f => f.corridas.some(c => c.id === id))).length
}, null, 2));
