import { textoHumano } from '$lib/modulos/persistente/textoHumanoModelo';
import registro from './comandosEscritorio.json';
import type { TareaObjetivo } from '$lib/servicios/objetivos';
import type { AgenteTraza } from '$lib/modulos/persistente/trazaAgente';
import type { EstadoAgente } from '$lib/servicios/registroAgentes';
import type { EstadoTarjeta } from '$lib/estado/tareasModelo';
import { tituloCorto } from '$lib/util/tituloCorto';
import { ventanas, type Lectura } from '$lib/modulos/cuotas/modelo';

export const comandosEscritorio = registro.map(([menu, id, nombre, atajo]) => ({ menu, id, nombre, atajo }));
export type AgenteActivo = {
  nombre: string;
  proyecto: string;
  modelo?: string;
  objetivo?: string;
  etapa?: string;
  mision?: string;
  rama?: string;
  fase?: { numero: number; texto: string; destino: readonly [proyecto: string, tarea: string, fase: string] };
};
export const aliasAgente = (nombre: string) => nombre.trim().toLowerCase().replace(/ api$/, '')
  .replace(/^claude code$/, 'claude').replace(/^antigravity$/, 'agy').replace(/^gemini cli$/, 'gemini')
  .replace(/^agente personalizado$/, 'personalizado');

const etapasAgente: Record<NonNullable<AgenteTraza['rol']>, string> = {
  supervisor: 'Planificar', planificador: 'Planificar', implementador: 'Implementar', auditor: 'Auditar', destrabador: 'Destrabar',
  redactor: 'Redactar', ejecutor: 'Ejecutar', verificador: 'Verificar',
};

type FaseActividad = Pick<TareaObjetivo, 'id' | 'criterio' | 'plan_fase' | 'estado' | 'mision' | 'variantes' | 'variante' | 'rama_fase'>;

export function actividadDeFases(
  tareas: readonly { id: string; titulo: string; proyecto: { id: string; nombre: string }; objetivo: { tareas: readonly FaseActividad[] } }[],
  porMision: ReadonlyMap<string, ReadonlyMap<string, AgenteTraza>>,
): AgenteActivo[] {
  return tareas.flatMap(t => t.objetivo.tareas.flatMap((fase, indice, fases) => {
    if (fase.estado !== 'en_curso' || !fase.mision) return [];
    const agentes = porMision.get(fase.mision);
    if (!agentes?.size) return [];
    const numero = indice + 1;
    const titulo = tituloCorto(fase.plan_fase?.titulo?.trim() || fase.criterio || '');
    const texto = [`Fase ${numero} de ${fases.length}`, titulo].filter(Boolean).join(' · ');
    return [...agentes.values()].map(agente => ({
      nombre: agente.nombre,
      proyecto: t.proyecto.nombre,
      objetivo: t.titulo.trim() || undefined,
      etapa: agente.rol && etapasAgente[agente.rol],
      mision: fase.mision ?? undefined,
      rama: fase.rama_fase ?? undefined,
      modelo: modeloDeFase(fase, agente),
      fase: { numero, texto, destino: [t.proyecto.id, t.id, fase.id] as const },
    }));
  }));
}

export function agruparActividad(activos: readonly AgenteActivo[]) {
  const grupos = new Map<string, AgenteActivo[]>();
  for (const activo of activos) {
    const id = aliasAgente(activo.nombre);
    const grupo = grupos.get(id);
    if (grupo) grupo.push(activo);
    else grupos.set(id, [activo]);
  }
  return grupos;
}

function subtituloActividad(activos: readonly AgenteActivo[]) {
  return activos.map(a => a.fase ? `${a.proyecto} · Fase ${a.fase.numero}` : a.proyecto).join(' / ');
}

export function motivosAgentes(tareas: readonly { titulo: string; objetivo: { tareas: readonly Pick<TareaObjetivo, 'estado' | 'motivo' | 'uso_intentos'>[] } }[]) {
  return new Map(tareas.flatMap(t => t.objetivo.tareas.flatMap((fase, i) => {
    const agente = fase.uso_intentos?.at(-1)?.agente;
    if (!agente || !fase.motivo?.trim() || !['bloqueada', 'fallida'].includes(fase.estado)) return [];
    return [[aliasAgente(agente), `${t.titulo} · fase ${i + 1}. ${textoHumano(fase.motivo).mensaje}`] as const];
  })));
}

export type EstadoLlave = 'valida' | 'invalida' | 'sin_probar';
export function agentesVisibles<T extends { estado: string }>(registro: readonly T[]) {
  return registro.filter(a => a.estado === 'Trabajando' || a.estado === 'Requiere atención');
}

export function fuenteAgenteSeleccionada(enAgentes: boolean, id: string, filas: readonly { id: string }[]) {
  if (enAgentes) return id && filas.some(f => f.id === id) ? `agente:${id}` : 'agentes';
}

export function estadoAgente(agente: EstadoAgente, activos: ReadonlyMap<string, readonly AgenteActivo[]>, bloqueados: ReadonlyMap<string, string>,
  actualizado: boolean, llaves?: ReadonlyMap<string, EstadoLlave>, cuotaAgotada?: string, actividadCompleta = actualizado) {
  const id = aliasAgente(agente.id);
  const actividad = activos.get(id);
  if (actividad?.length) return {
    estado: 'Trabajando', actividad, subtitulo: subtituloActividad(actividad),
    modelo: [...new Set(actividad.flatMap(a => a.modelo ? [a.modelo] : []))].join(' · ') || undefined,
  };
  const motivo = actualizado ? bloqueados.get(id) : undefined;
  if (motivo || cuotaAgotada) return { estado: 'Requiere atención', motivo: motivo || cuotaAgotada };
  if (agente.api) {
    const llave = llaves?.get(id);
    if (llaves && !llave) return { estado: 'Falta llave', motivo: 'Guarda una llave de API en Ajustes → Cuentas.' };
    if (llave === 'invalida') return { estado: 'Requiere atención', motivo: 'Reemplaza la llave de API inválida en Ajustes → Cuentas.' };
    if (llave === 'valida' && actividadCompleta) return { estado: 'En reposo' };
  } else {
    if (agente.estado_sesion === 'sin_sesion') return { estado: 'Sin sesión', motivo: `Inicia sesión en ${agente.nombre}.` };
    if (agente.estado_sesion === 'error_de_ejecucion') return { estado: 'Requiere atención', motivo: `Revisa los permisos y la instalación de ${agente.nombre}. Falló la comprobación de sesión.` };
    if (agente.instalado && actividadCompleta && agente.estado_sesion === 'sesion_activa') return { estado: 'En reposo' };
  }
  return { estado: 'Sin dato' };
}

const horaCuota = new Intl.DateTimeFormat('es-CR', { hour: '2-digit', minute: '2-digit', hourCycle: 'h23' });
const diaCuota = new Intl.DateTimeFormat('es-CR', { weekday: 'long' });
const fechaCuota = new Intl.DateTimeFormat('es-CR', { day: 'numeric', month: 'short' });

export function textoReinicio(marca: number | null, ahora = Date.now()) {
  if (marca === null || !Number.isFinite(marca) || marca <= ahora) return 'sin hora de reinicio';
  const fecha = new Date(marca);
  const hoy = new Date(ahora);
  const hora = horaCuota.format(fecha);
  if (fecha.toDateString() === hoy.toDateString()) return `reinicia a las ${hora}`;
  const semana = new Date(hoy.getFullYear(), hoy.getMonth(), hoy.getDate() + 7);
  return `reinicia el ${fecha < semana ? diaCuota.format(fecha) : fechaCuota.format(fecha)} ${hora}`;
}

export function motivoCuotaAgotada(lectura: Lectura | undefined, ahora: number) {
  // El registro de sesiones consulta el perfil predeterminado del CLI.
  const agotada = lectura?.cuenta === 'predeterminada' && ventanas(lectura, ahora)
    .find(v => v.restante === 0 && !v.reinicioPasado);
  if (agotada) return `Cuota de ${agotada.nombre.toLowerCase()} agotada · ${textoReinicio(agotada.marcaReinicio, ahora)}.`;
}

export function proyectoVisible(estado: string, tareas: readonly { estado: EstadoTarjeta }[], fijado: boolean) {
  return fijado || estado === 'curso' || tareas.some(t => t.estado === 'trabajando' || t.estado === 'necesita' || t.estado === 'error');
}

export function anchoInspector(ancho: number) {
  return Number.isFinite(ancho) ? Math.min(420, Math.max(230, ancho)) : 300;
}

export function comandoTeclado(evento: Pick<KeyboardEvent, 'key' | 'code' | 'metaKey' | 'ctrlKey' | 'altKey' | 'shiftKey'>, mac: boolean) {
  const tecla = evento.code === 'Digit0' || (evento.shiftKey && /^Digit[0-9]$/.test(evento.code))
    ? evento.code.slice(-1)
    : evento.altKey && /^Key[A-Z]$/.test(evento.code)
      ? evento.code.slice(-1).toLowerCase()
      : evento.key.toLowerCase();
  return comandosEscritorio.find(({ atajo }) => {
    if (atajo === 'Ctrl+Super+S') return tecla === 's' && evento.ctrlKey && !evento.altKey &&
      (mac ? evento.metaKey && !evento.shiftKey : !evento.metaKey && evento.shiftKey);
    const partes = atajo.toLowerCase().split('+');
    return partes[0] === 'cmdorctrl' && tecla === partes.at(-1) && evento.metaKey === mac &&
      evento.ctrlKey === !mac && evento.altKey === partes.includes('alt') && evento.shiftKey === partes.includes('shift');
  })?.id;
}

export function rutaArchivo(raiz: string | undefined, archivo: string) {
  const partes = archivo.replaceAll('\\', '/').split('/');
  if (!raiz || !partes[0] || /^[A-Za-z]:/.test(archivo) || partes.includes('..')) return;
  return raiz.replace(/[\\/]$/, '') + '/' + partes.join('/');
}

export function modeloDeFase(fase: Pick<TareaObjetivo, 'variantes' | 'variante'>, agente?: AgenteTraza) {
  const variante = fase.variante === undefined ? undefined : fase.variantes?.[fase.variante];
  const manifiestos = (variante ? [variante] : fase.variantes ?? []).map(v => v.manifiesto);
  const modelos = manifiestos.flatMap(m => {
    if (agente?.rol === 'auditor' || agente?.rol === 'supervisor') {
      return leerModelo(m[agente.rol === 'auditor' ? 'auditor_config' : 'supervisor_config']);
    }
    if (!Array.isArray(m.assignments)) return [];
    return m.assignments.flatMap(a => a && typeof a.agent === 'string' &&
      (!agente || aliasAgente(a.agent) === aliasAgente(agente.nombre)) ? leerModelo(a.config) : []);
  });
  return [...new Set(modelos)].join(' · ') || undefined;
}

function leerModelo(config: unknown) {
  if (!config || typeof config !== 'object' || !('modelo' in config) || typeof config.modelo !== 'string') return [];
  return config.modelo.trim() ? [config.modelo] : [];
}
