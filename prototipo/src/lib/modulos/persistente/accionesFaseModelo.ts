import type { ObjetivoPersistente, TareaObjetivo } from './contrato';
import { ejecucionAutomatica, siguientePasoTarea } from './modelo';
import { puedeAmpliarAlcance } from './alcance';
import { puedeCancelarFase, puedeIntegrarFase, puedeReejecutarFase } from './faseModelo';
import { motivoCorrida } from './corridaDetenida';
import type { MarcaConfirmacion } from '$lib/ui/Confirmacion.svelte';

export type ResultadoAccion = { texto: string; error?: boolean; confirmacion?: MarcaConfirmacion };
export type EjecutarAccion = (fn: () => Promise<unknown>, mensaje?: string) => void;
export type EjecutarAccionFase = (id: string, fn: () => Promise<unknown>, mensaje?: string) => void;

export interface GestionFase {
  alAprobarTarea: (objId: string, tareaId: string, origen: string) => void;
  alDescartarTarea: (objId: string, tareaId: string) => void;
  alRevisarRecuperacion: (objId: string, tareaId: string) => void;
  alConfirmarBase: (objId: string, tareaId: string, base: string) => void;
  alAbrirDivision: (objId: string, tareaId: string, revision: number) => void;
  alPrepararReversion: (objId: string, tareaId: string, candidato: string) => void;
  alRecuperarUltima: (objId: string, tareaId: string) => void;
}

export const accionesPrincipales = {
  continuar: { texto: 'Reanudar fase', consecuencia: 'Esto puede iniciar agentes y usar cuota.' },
  revisarRecuperacion: { texto: 'Revisar recuperación', consecuencia: 'Registra la revisión antes de autorizar otro intento.' },
  revisarIntegracion: { texto: 'Revisar integración', consecuencia: 'Comprueba la entrega y abre la revisión para decidir si la integras.' },
  recuperar: { texto: 'Recuperar última entrega', consecuencia: 'Comprueba la entrega guardada sin iniciar agentes.' },
  actividad: { texto: 'Ver actividad en vivo', consecuencia: '' },
  confirmarBase: { texto: 'Confirmar base Git', consecuencia: 'Registra la base integrada que incluye las dependencias.' },
} as const;

type Principal = keyof typeof accionesPrincipales;
export type AccionAdicional = 'dividir' | 'revertir' | 'descartar' | 'cancelar' | 'reejecutar' | 'ampliar';

function esperaPrimerIntento(t: Pick<TareaObjetivo, 'estado' | 'revision_manual' | 'intentos'>) {
  return t.estado === 'pendiente' && t.revision_manual && t.intentos === 0;
}

export function reservaContinuarFase<T extends Pick<TareaObjetivo, 'estado' | 'revision_manual' | 'intentos'>>(t: T) {
  return t.estado === 'esperando_aprobacion' || esperaPrimerIntento(t);
}

export function decidirAccionesFase(objetivo: ObjetivoPersistente, t: TareaObjetivo, gestionar = true) {
  const automatica = ejecucionAutomatica(objetivo);
  const basePendienteLegada = automatica && t.intentos === 0 && t.estado === 'esperando_aprobacion'
    && /^BLOQUEO: (integre la rama de la dependencia con confirmar_integracion|confirme una base Git que incluya las dependencias)/.test(t.motivo);
  const bloqueoRegistrado = t.estado === 'esperando_aprobacion' && t.motivo?.startsWith('BLOQUEO:') && !basePendienteLegada;
  const bloqueada = t.estado === 'bloqueada' || bloqueoRegistrado;
  const faltaBase = gestionar && !automatica && t.depende_de?.length > 0 && t.intentos === 0
    && !t.base_integrada && !objetivo.cancelado && ['pendiente', 'esperando_aprobacion'].includes(t.estado);
  const dependencia = faltaBase ? objetivo.tareas.findIndex(fase => t.depende_de.includes(fase.id)
    && puedeIntegrarFase(fase)) : -1;
  const integrarDependencia = dependencia < 0 ? null : { id: objetivo.tareas[dependencia].id, numero: dependencia + 1 };
  const confirmarBase = faltaBase && !integrarDependencia;
  const intentosAgotados = t.intentos >= objetivo.politica.intentos_totales;
  const porIntegrar = puedeIntegrarFase(t);
  const enCurso = puedeCancelarFase(t);
  const incompleta = t.estado === 'parcial' || t.estado === 'fallida';
  let principal: Principal | null = null;
  let deshabilitada = false;
  let motivo = siguientePasoTarea(basePendienteLegada ? { ...t, estado: 'pendiente' } : t, objetivo.politica.intentos_totales, objetivo);
  if (enCurso) {
    motivo = t.mision ? 'Sin paso activo informado por el motor.' : 'Esperando que el motor asigne una corrida.';
    if (t.mision) principal = 'actividad';
  } else if (porIntegrar) {
    motivo = t.motivo?.startsWith('INTEGRACION_CAMBIOS_LOCALES:')
      ? t.motivo.slice('INTEGRACION_CAMBIOS_LOCALES:'.length).trim() : 'La fase está verificada y pendiente de integrar.';
    if (!automatica) principal = 'revisarIntegracion';
  } else if (t.estado === 'verificada' && t.integrada_en) {
    motivo = t.rama_integracion ? `Integrada en ${t.rama_integracion} (${t.integrada_en.slice(0, 7)})`
      : automatica ? `Integrada (${t.integrada_en.slice(0, 7)})` : 'La fase está verificada e integrada.';
  } else if (bloqueada) {
    motivo = t.estado === 'bloqueada' && !objetivo.pausado
      ? 'Pausa la tarea para revisar la recuperación.'
      : 'Revisa la causa registrada para recuperar la fase.';
    if (gestionar && !integrarDependencia && !(automatica && t.rama_fase)) principal = 'revisarRecuperacion';
  } else if (incompleta) {
    if (t.estado === 'parcial') motivo = 'La fase dejó una entrega sin verificar.';
    if (gestionar && t.checkpoint) principal = 'recuperar';
  } else if (t.estado === 'descartada' && (objetivo.cancelado || t.motivo?.startsWith('Fase cancelada'))) {
    motivo = 'La fase fue cancelada. Su historial se conserva.';
  } else if (gestionar && !automatica && !integrarDependencia && reservaContinuarFase(t)) {
    principal = 'continuar';
    deshabilitada = objetivo.cancelado || objetivo.vencido || (t.estado === 'esperando_aprobacion' && intentosAgotados);
  } else if (confirmarBase && t.estado === 'pendiente') {
    principal = 'confirmarBase';
    deshabilitada = objetivo.vencido;
  }

  if (objetivo.cancelado && (t.estado === 'pendiente' || t.estado === 'esperando_aprobacion')) {
    motivo = 'La tarea fue cancelada.';
  } else if (objetivo.vencido && (t.estado === 'pendiente' || t.estado === 'esperando_aprobacion')) {
    motivo = 'La tarea venció. Ya no puede iniciar nuevos intentos.';
  } else if (confirmarBase && principal === 'continuar' && !intentosAgotados) {
    motivo = 'Antes de continuar, confirma la versión del código desde la que arranca esta fase: debe incluir los cambios de las fases de las que depende.';
  }

  const mas: AccionAdicional[] = [];
  if (gestionar && objetivo.pausado && !objetivo.cancelado) {
    if (t.estado === 'pendiente' && t.intentos === 0 && !t.division_aplicada) mas.push('dividir');
    if (t.estado === 'verificada' && !automatica) mas.push('revertir');
  }
  if (gestionar && ['pendiente', 'esperando_aprobacion', 'fallida'].includes(t.estado)) mas.push('descartar');
  if (enCurso) mas.push('cancelar');
  if (!automatica && puedeReejecutarFase(t)) mas.push('reejecutar');
  if (objetivo.politica.permisos == null && objetivo.pausado && !objetivo.cancelado &&
      !objetivo.tareas.some(puedeCancelarFase) && puedeAmpliarAlcance(t)) mas.push('ampliar');

  const informe = t.estado === 'descartada' ? '' : motivoCorrida(t.motivo?.trim() ?? '');
  return { principal, motivo, informe, deshabilitada, mas, confirmarBase, integrarDependencia, porIntegrar, basePendienteLegada };
}

export function accionPrincipalVisible(principal: Principal | null, decisionCompartida: boolean) {
  return decisionCompartida && principal === 'continuar' ? null : principal;
}

export function extractoConsigna(criterio: string) {
  const texto = criterio.trim();
  const compacto = texto.replace(/\s+/g, ' ');
  const caracteres = [...compacto];
  const limite = 120;
  return caracteres.length > limite
    ? { extracto: `${caracteres.slice(0, limite - 1).join('').trimEnd()}…`, completa: texto }
    : { extracto: compacto, completa: '' };
}
