// Modelo puro del diagrama de orquestación: convierte la evidencia que Fiber escribe en disco
// (receipts, changed_files, audit_verdict, status, extra) en nodos, etiquetas y historial.
// Nada se inventa: sin corridas, cada nodo queda «sin corridas» y el historial vacío.
import type { Proyecto } from '$lib/tipos';

export type Recibo = { agent: string; role: string; executable: string; exit_code: number; termination: string; start_ms?: number; end_ms?: number };

export type Evidencia = {
  run_id: string;
  project_id: string;
  mode: string;
  status: string; // VERIFIED | BLOCKED | FAILED | RUNNING…
  objective: string;
  changed_files: string[];
  provider_invocations: number;
  receipts: Recibo[];
  audit_verdict?: string | null;
  error?: string | null;
  extra?: { isolation?: string; reason?: string; cycles?: number } | null;
};

export type IdAgente = 'orquesta' | 'codex' | 'agy' | 'audita' | 'sandbox' | 'candidato';
export type Tono = 'ok' | 'vivo' | 'alerta' | 'error' | 'neutro';
export type Etiqueta = { texto: string; tono: Tono };

export type AgenteOrq = {
  id: IdAgente;
  titulo: string;
  detalle: string;
  etiqueta: Etiqueta;
  /** Recibos reales de este nodo en la corrida elegida. */
  recibos: Recibo[];
};

export type AristaOrq = { id: string; desde: IdAgente; hasta: IdAgente; paso: number; etiqueta: string };

/** Topología fija del orquestador: quién habla con quién, en orden de pasos. */
export const ARISTAS: AristaOrq[] = [
  { id: 'a1', desde: 'orquesta', hasta: 'codex', paso: 1, etiqueta: 'plan' },
  { id: 'a2', desde: 'orquesta', hasta: 'agy', paso: 2, etiqueta: 'plan' },
  { id: 'a3', desde: 'codex', hasta: 'sandbox', paso: 3, etiqueta: 'cambios' },
  { id: 'a4', desde: 'agy', hasta: 'sandbox', paso: 4, etiqueta: 'cambios' },
  { id: 'a5', desde: 'sandbox', hasta: 'candidato', paso: 5, etiqueta: 'candidato' },
  { id: 'a6', desde: 'candidato', hasta: 'audita', paso: 6, etiqueta: 'revisión' },
  { id: 'a7', desde: 'audita', hasta: 'orquesta', paso: 7, etiqueta: 'veredicto' },
];

/**
 * Corridas del proyecto. Fiber guarda cada corrida con `project_id` = id del trabajo de Supabase con el que se lanzó
 * (`iniciar_mision_fiber`), así que el enlace real es `Proyecto.trabajo_id`. También se aceptan el id del proyecto
 * o el de su sesión por si una corrida se lanzó con ellos. Nunca se asigna una corrida a un proyecto por parecido.
 * Más reciente primero (orden de entrada).
 */
export function corridasDeProyecto(todas: Evidencia[], p: Pick<Proyecto, 'id' | 'sesion_id' | 'trabajo_id'>): Evidencia[] {
  const ids = [p.id, p.sesion_id, p.trabajo_id].filter((x): x is string => !!x);
  return todas.filter((e) => ids.includes(e.project_id));
}

const esAgy = (a: string) => a === 'agy' || a === 'antigravity';
const ok = (r: Recibo) => r.exit_code === 0;

function etiquetaImplementador(rs: Recibo[], ev: Evidencia | undefined): Etiqueta {
  if (!ev) return { texto: 'sin corridas', tono: 'neutro' };
  if (!rs.length) return { texto: 'sin invocación', tono: 'neutro' };
  if (rs.some((r) => !ok(r))) return { texto: 'falló', tono: 'error' };
  if (ev.status === 'RUNNING') return { texto: 'implementando', tono: 'vivo' };
  if ((ev.extra?.cycles ?? 1) > 1) return { texto: 'reparando', tono: 'alerta' };
  return { texto: 'hecho', tono: 'ok' };
}

function etiquetaAuditor(rs: Recibo[], ev: Evidencia | undefined): Etiqueta {
  if (!ev) return { texto: 'sin corridas', tono: 'neutro' };
  const v = ev.audit_verdict?.toUpperCase();
  if (v === 'PASS') return { texto: 'aprobó', tono: 'ok' };
  if (v === 'REPAIR' || v === 'FAIL') return { texto: 'pidió reparar', tono: 'alerta' };
  if (rs.length) return { texto: v ?? 'sin veredicto', tono: 'neutro' };
  return { texto: 'sin auditoría', tono: 'neutro' };
}

function etiquetaOrquesta(rs: Recibo[], ev: Evidencia | undefined): Etiqueta {
  if (!ev) return { texto: 'sin corridas', tono: 'neutro' };
  if (ev.status === 'RUNNING') return { texto: 'orquestando', tono: 'vivo' };
  if (!rs.length) return { texto: 'sin plan', tono: 'neutro' };
  if (!ok(rs[0])) return { texto: 'plan falló', tono: 'error' };
  return { texto: 'plan listo', tono: 'ok' };
}

function etiquetaSandbox(ev: Evidencia | undefined): Etiqueta {
  if (!ev) return { texto: 'sin corridas', tono: 'neutro' };
  if (ev.status === 'RUNNING') return { texto: 'probando', tono: 'vivo' };
  if (ev.status === 'VERIFIED') return { texto: 'pruebas OK', tono: 'ok' };
  if (ev.extra?.reason === 'TESTS_EXEC_FAILED') return { texto: 'pruebas fallaron', tono: 'error' };
  return { texto: 'sin resultado', tono: 'neutro' };
}

function etiquetaCandidato(ev: Evidencia | undefined): Etiqueta {
  if (!ev) return { texto: 'sin corridas', tono: 'neutro' };
  if (ev.status === 'VERIFIED') return { texto: 'verificado', tono: 'ok' };
  if (ev.status === 'RUNNING') return { texto: 'esperando', tono: 'vivo' };
  if (ev.status === 'BLOCKED') return { texto: 'bloqueado', tono: 'alerta' };
  return { texto: 'sin fusionar', tono: 'error' };
}

/** Nodos del diagrama para la corrida elegida (o sin datos si no hay ninguna). */
export function agentesDe(ev: Evidencia | undefined): AgenteOrq[] {
  const rs = ev?.receipts ?? [];
  const sup = rs.filter((r) => r.role === 'supervisor');
  const codex = rs.filter((r) => r.role === 'implementer' && r.agent === 'codex');
  const agy = rs.filter((r) => r.role === 'implementer' && esAgy(r.agent));
  const aud = rs.filter((r) => r.role === 'auditor');
  const archivos = ev?.changed_files.length ?? 0;
  return [
    { id: 'orquesta', titulo: 'Claude · orquesta', detalle: 'supervisa el plan', etiqueta: etiquetaOrquesta(sup, ev), recibos: sup },
    { id: 'codex', titulo: 'Codex · implementa', detalle: 'implementador', etiqueta: etiquetaImplementador(codex, ev), recibos: codex },
    { id: 'agy', titulo: 'Antigravity · implementa', detalle: 'implementador', etiqueta: etiquetaImplementador(agy, ev), recibos: agy },
    { id: 'audita', titulo: 'Claude · audita', detalle: 'independiente · solo lectura', etiqueta: etiquetaAuditor(aud, ev), recibos: aud },
    { id: 'sandbox', titulo: 'Motor · sandbox', detalle: ev?.extra?.isolation ? `aislamiento ${ev.extra.isolation}` : 'pruebas aisladas', etiqueta: etiquetaSandbox(ev), recibos: [] },
    { id: 'candidato', titulo: 'Candidato', detalle: ev ? `${archivos} archivo${archivos === 1 ? '' : 's'} cambiado${archivos === 1 ? '' : 's'}` : 'rama candidata', etiqueta: etiquetaCandidato(ev), recibos: [] },
  ];
}

export const textoInvocaciones = (ev: Evidencia | undefined) =>
  ev ? `${ev.receipts.length} invocacion${ev.receipts.length === 1 ? '' : 'es'} en esta corrida` : 'sin corridas';

export const ESTADO_CORRIDA: Record<string, string> = {
  VERIFIED: 'Verificada', BLOCKED: 'Bloqueada', FAILED: 'Fallida', RUNNING: 'En curso',
};
export const textoEstadoCorrida = (s: string) => ESTADO_CORRIDA[s] ?? s;

export type EntradaHistorial = {
  run_id: string;
  estado: string;
  objetivo: string;
  invocaciones: { rol: string; salida: number; terminacion: string; ok: boolean }[];
  archivos: string[];
  veredicto: string | null;
  error: string | null;
  ciclos: number | null;
  razon: string | null;
};

const ROL: Record<string, string> = { supervisor: 'Supervisión', implementer: 'Implementación', auditor: 'Auditoría' };

/** Historial de un nodo: cada corrida del proyecto en la que participó, con lo que dejó la evidencia. */
export function historialDe(id: IdAgente, corridas: Evidencia[]): EntradaHistorial[] {
  const ver = (ev: Evidencia): Recibo[] => agentesDe(ev).find((a) => a.id === id)?.recibos ?? [];
  const sinRecibos = id === 'sandbox' || id === 'candidato';
  return corridas
    .filter((ev) => sinRecibos || ver(ev).length)
    .map((ev) => ({
      run_id: ev.run_id,
      estado: textoEstadoCorrida(ev.status),
      objetivo: ev.objective,
      invocaciones: ver(ev).map((r) => ({ rol: ROL[r.role] ?? r.role, salida: r.exit_code, terminacion: r.termination, ok: ok(r) })),
      archivos: id === 'orquesta' || id === 'audita' ? [] : ev.changed_files,
      veredicto: id === 'audita' || id === 'candidato' ? ev.audit_verdict ?? null : null,
      error: ev.error ?? null,
      ciclos: ev.extra?.cycles ?? null,
      razon: ev.extra?.reason ?? null,
    }));
}
