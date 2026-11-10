import { listarProyectos, listarMisiones, detalleMision } from '../tauri-client.js';

export function estado(valor) {
  const estados = { RUNNING: 'activo', EN_CURSO: 'activo', VERIFIED: 'verificado', PASS: 'verificado', FAILED: 'fallido', BLOCKED: 'bloqueado', BLOCK: 'bloqueado', CANCELLED: 'cancelado', REPAIR: 'reparando' };
  return Object.hasOwn(estados, valor) ? estados[valor] : 'pendiente';
}

export function estadoEvento(evento, estadoRun = 'pendiente') {
  const tipo = evento.tipo.toLowerCase();
  if (/cancel/.test(tipo)) return 'cancelado';
  if (/block/.test(tipo)) return 'bloqueado';
  if (/failed|fall/.test(tipo)) return 'fallido';
  if (/repair/.test(tipo)) return 'reparando';
  if (tipo === 'mission_finished') return estadoRun;
  if (/completed|complet|verific|passed|approved/.test(tipo)) return 'verificado';
  if (/started|inici/.test(tipo)) return 'activo';
  return 'pendiente';
}

export function adaptarRun(resumen, detalle = null) {
  const eventos = detalle?.eventos ?? [];
  const roles = [
    [resumen.supervisor, 'Orquestador'],
    ...(resumen.implementadores ?? []).map(id => [id, 'Implementador']),
    [resumen.auditor, 'Auditor independiente'],
  ].filter(([id]) => id);
  return {
    id: resumen.id, proyectoId: resumen.proyecto_id, nombre: resumen.objetivo || resumen.id,
    estado: estado(resumen.veredicto || resumen.estado), candidato: resumen.candidato_sha ?? null, ejemplo: false,
    fases: eventos.map(ev => ({ id: String(ev.id), numero: 0, nombre: ev.fase || ev.tipo,
      agente: ev.agente, rol: ev.rol ?? null, estado: estadoEvento(ev, estado(resumen.veredicto || resumen.estado)),
      en: ev.en, detalle: ev.resumen ?? '' })).map((f, i) => ({ ...f, numero: i + 1 })),
    agentes: roles.map(([nombre, rol], index) => {
      const recibos = (detalle?.recibos ?? []).filter(r => r.agente === nombre && (rol !== 'Auditor independiente' || /audit/i.test(r.rol)) && (rol !== 'Orquestador' || !/audit/i.test(r.rol)));
      const ultimo = recibos.at(-1);
      const recientes = eventos.filter(e => e.agente === nombre && (rol === 'Implementador' || (rol === 'Orquestador' ? !/audit/i.test(e.rol ?? '') : /audit/i.test(e.rol ?? ''))));
      const evento = recientes.at(-1);
      const estadoAgente = evento && (!ultimo || evento.en > ultimo.finalizado_en) ? estadoEvento(evento) : ultimo ? (ultimo.exit_code === 0 ? 'verificado' : 'fallido') : 'pendiente';
      // shortcut: el backend no expone modelo, esfuerzo ni extensiones; mantener ausencias hasta ampliar su contrato.
      return { id: `${nombre}-${index}`, nombre, rol, modelo: null, esfuerzo: null,
        tokens: recibos.length ? recibos.reduce((n,r) => n + (r.tokens?.total_tokens ?? 0), 0) : null,
        estado: estadoAgente,
        actividad: recientes.at(-1)?.resumen ?? 'Sin actividad registrada',
        archivos: [...new Set((detalle?.ciclos ?? []).flatMap(c => c.candidato?.archivos ?? []).filter(f => f.agent === nombre && rol === 'Implementador').map(f => f.path))],
        lunas: [],
        // shortcut: últimos 128 mil caracteres; ampliar cuando Fiber exponga historial paginado.
        salida: [
          ...recibos.map(r => `[${r.fase}] ${r.cola_salida ?? ''}`),
          ...recientes.map(e => `[${e.en}] ${e.resumen}${e.detalle ? `\n${e.detalle}` : ''}`),
        ].join('\n').slice(-128_000),
      };
    }),
  };
}

export function adaptarUniverso(proyectos, misiones) {
  const grupos = new Map(proyectos.map(p => [p.id, { id: p.id, nombre: p.nombre, runs: [], activa: false }]));
  for (const m of misiones) {
    if (!grupos.has(m.proyecto_id)) grupos.set(m.proyecto_id, { id: m.proyecto_id, nombre: m.proyecto_nombre || m.proyecto_id, runs: [], activa: false });
    const g = grupos.get(m.proyecto_id);
    const run = adaptarRun(m);
    g.runs.push(run); g.activa ||= run.estado === 'activo' || run.estado === 'reparando';
  }
  return { galaxias: [...grupos.values()], ejemplo: false };
}

export const adaptadorReal = {
  async universo() { const [p, m] = await Promise.all([listarProyectos(), listarMisiones()]); return adaptarUniverso(p, m); },
  async run(id) { const d = await detalleMision(id); return adaptarRun(d.resumen, d); },
};
