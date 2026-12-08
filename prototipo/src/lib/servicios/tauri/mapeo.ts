import type { Caso, Dispositivo, Proyecto, Propuesta, Reunion, Turno } from '$lib/tipos';
import { UMBRAL_CASO } from '../tipos';

type Sesion = { id: string; creada: string; cliente: { nombre: string; rubro?: string }; estado: string; hallazgos: number; contradicciones: number };
type Item = { tipo: string; texto: string; cita?: string; cita2?: string; pregunta?: string };
export type DetalleSesion = {
  proyecto_id?: string | null;
  estado?: string;
  sesion: Pick<Sesion, 'id' | 'creada' | 'cliente'> & { dispositivo: { id: string }; transcripcion: { turnos: { quien: string; t: string | null; texto: string }[] }; requisitos: { items: Item[] } };
};

const fecha = (valor: string) => new Date(valor).toLocaleDateString('es', { day: 'numeric', month: 'short' });
const hora = (valor: string) => new Date(valor).toLocaleTimeString('es', { hour: '2-digit', minute: '2-digit' });

export function mapearDispositivos(respuesta: { dispositivos: { id: string; nombre: string; sistema: 'mac' | 'windows'; ultimo_latido: string; en_linea: boolean }[] }): Dispositivo[] {
  return respuesta.dispositivos.map((d) => ({ id: d.id, nombre: d.nombre, sistema: d.sistema, detalle: `Último latido: ${fecha(d.ultimo_latido)} ${hora(d.ultimo_latido)}`, enLinea: d.en_linea }));
}

export function mapearProyectos(respuesta: { proyectos: (Omit<Proyecto, 'estadoTexto' | 'x' | 'y'> & { estado_texto: string; x?: number; y?: number })[] }): Proyecto[] {
  return respuesta.proyectos.map((p, i) => ({ ...p, estadoTexto: p.estado_texto, x: p.x ?? (i % 2) * 56, y: p.y ?? i * 180 }));
}

export function mapearProyecto(crudo: unknown): Proyecto {
  const p = (crudo && typeof crudo === 'object' && 'proyecto' in crudo && (crudo as Record<string, unknown>).proyecto)
    ? ((crudo as Record<string, unknown>).proyecto as Record<string, unknown>)
    : (crudo as Record<string, unknown>);
  const nombre = typeof p?.nombre === 'string' ? p.nombre : '';
  const iniciales = typeof p?.iniciales === 'string' && p.iniciales
    ? p.iniciales
    : nombre.split(/\s+/).slice(0, 2).map((x: string) => x[0] || '').join('').toUpperCase() || 'PR';
  const estadoTexto = typeof p?.estado_texto === 'string'
    ? p.estado_texto
    : (typeof p?.estadoTexto === 'string' ? p.estadoTexto : 'Proyecto creado');

  return {
    id: typeof p?.id === 'string' ? p.id : `proy-${Date.now()}`,
    nombre,
    iniciales,
    color: typeof p?.color === 'string' ? p.color : 'var(--pri)',
    estado: (p?.estado as Proyecto['estado']) ?? 'nuevo',
    estadoTexto,
    subtitulo: typeof p?.subtitulo === 'string' ? p.subtitulo : estadoTexto,
    x: typeof p?.x === 'number' ? p.x : 0,
    y: typeof p?.y === 'number' ? p.y : 0,
    resumen: (p?.resumen as Proyecto['resumen']) ?? { texto: estadoTexto, pasos: 0, filas: [] },
    etapas: Array.isArray(p?.etapas) ? (p.etapas as Proyecto['etapas']) : [],
    dispositivo: typeof p?.dispositivo === 'string' ? p.dispositivo : (typeof p?.dispositivo_id === 'string' ? p.dispositivo_id : ''),
    dispositivo_id: typeof p?.dispositivo_id === 'string' ? p.dispositivo_id : (typeof p?.dispositivo === 'string' ? p.dispositivo : undefined),
    sesion_id: typeof p?.sesion_id === 'string' && p.sesion_id ? p.sesion_id : undefined,
    trabajo_id: typeof p?.trabajo_id === 'string' ? p.trabajo_id : undefined,
    tareas: Array.isArray(p?.tareas) ? (p.tareas as Proyecto['tareas']) : [],
    nuevo: typeof p?.nuevo === 'boolean' ? p.nuevo : true,
    repo: typeof p?.repo === 'string' ? p.repo : undefined,
    base_commit: typeof p?.base_commit === 'string' ? p.base_commit : undefined,
  };
}

export function mapearTurnos(detalle: DetalleSesion): Turno[] {
  const citas = new Set(detalle.sesion.requisitos.items.filter((i) => i.tipo === 'contradiccion').flatMap((i) => [i.cita, i.cita2].filter((c): c is string => !!c)));
  return detalle.sesion.transcripcion.turnos.map((t) => ({ quien: t.quien === 'fde' ? 'fde' : t.quien === 'sin_pista' ? 'sin' : 'emp', t: t.t ?? '', texto: t.texto, ...(citas.has(t.texto) ? { choque: true } : {}) }));
}

export function mapearCasos(respuesta: { hay_caso?: boolean; casos: { fingerprint: string; mensaje: string; tool: string; error_class: string; similitud: number | null }[] }): Caso[] {
  if (respuesta.hay_caso === false) return [];
  return respuesta.casos.filter((c) => c.similitud !== null && c.similitud >= UMBRAL_CASO).map((c) => ({ k: c.fingerprint, sim: c.similitud!, titulo: c.mensaje, meta: `${c.tool} · ${c.error_class}` }));
}

export function mapearReuniones(respuesta: { sesiones: Sesion[] }): Reunion[] {
  return respuesta.sesiones.map((s) => ({ id: s.id, cuando: fecha(s.creada), hora: hora(s.creada), cliente: s.cliente.nombre, detalle: `${s.hallazgos} hallazgos · ${s.estado}` }));
}

export function mapearPropuesta(detalle: DetalleSesion | null): Propuesta | null {
  if (!detalle) return null;
  const s = detalle.sesion;
  const items = s.requisitos.items;
  const contradicciones = items.filter((i) => i.tipo === 'contradiccion');
  const requisito = items.find((i) => i.tipo === 'requisito');
  const nombre = s.cliente.nombre;
  return {
    transcripcion: nombre,
    cuando: `${fecha(s.creada)} · ${hora(s.creada)}`,
    datos: [
      { paso: 'nombre', dt: 'Proyecto', dd: nombre, nota: s.cliente.rubro ?? '' },
      { paso: 'requisitos', dt: 'Requisitos', dd: `${items.length} extraídos`, nota: requisito?.texto ?? '' },
      { paso: 'contradicciones', dt: 'Por aclarar', dd: `${contradicciones.length} contradicciones`, nota: contradicciones[0]?.pregunta ?? '', alerta: contradicciones.length > 0 },
    ],
    proyecto: {
      id: s.id, nombre, iniciales: nombre.split(/\s+/).slice(0, 2).map((p) => p[0]).join('').toUpperCase(), color: 'var(--pri)',
      estado: 'nuevo', estadoTexto: 'Requisitos listos', subtitulo: 'Requisitos listos', x: 0, y: 0, nuevo: true,
      dispositivo: s.dispositivo.id, dispositivo_id: s.dispositivo.id, sesion_id: s.id, tareas: [],
      resumen: { texto: requisito?.texto ?? nombre, pasos: 2, filas: [{ dt: 'Requisitos', dd: `${items.length}` }, { dt: 'Por aclarar', dd: `${contradicciones.length}`, alerta: contradicciones.length > 0 }] },
      etapas: [
        { id: `${s.id}-entrevista`, tipo: 'ENTREVISTA', estado: 'ok', titulo: `Entrevista con ${nombre}`, resumen: { texto: 'Sesión importada desde el bot de reuniones.', filas: [] } },
        { id: `${s.id}-requisitos`, tipo: 'REQUISITOS', estado: 'curso', titulo: `Lo que necesita ${nombre}`, resumen: { texto: requisito?.texto ?? '', filas: [] } },
      ],
    },
  };
}
