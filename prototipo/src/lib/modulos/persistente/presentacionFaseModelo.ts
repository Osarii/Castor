import type { EvidenciaFase, ObjetivoPersistente, TareaObjetivo } from './contrato';
import { decidirAccionesFase, extractoConsigna } from './accionesFaseModelo';
import { pruebasDeAuditoriaConfirmadas } from './auditoriaModelo';
import { corridaDetenida } from './corridaDetenida';
import { ejecucionAutomatica, etiquetaEstadoTarea } from './modelo';
import { motivoLegible } from '../proyecto/tableroModelo';
import { detalleFalloFase } from './textoHumanoModelo';
import { causaNoCompletada } from './clasificadorFalloModelo';
import { leerAgenteTraza } from './trazaAgente';
import { nombreProveedor } from './resumenFases';

export function mensajeEsperaCuota(espera: NonNullable<TareaObjetivo['espera_cuota']>): string {
  const nombre = nombreProveedor(espera.agente);
  if (espera.hora_conocida && Number.isFinite(espera.hasta_unix)) {
    const fecha = new Date(espera.hasta_unix * 1000);
    if (Number.isFinite(fecha.getTime())) {
      const hora = `${fecha.getHours()}:${String(fecha.getMinutes()).padStart(2, '0')}`;
      return `Esperando cuota de ${nombre} · vuelve a las ${hora}`;
    }
  }
  return `Esperando cuota de ${nombre} · reintento automático`;
}

export function corridaParaDiagnostico(fase: TareaObjetivo) {
  if (!['fallida', 'fallida_auditoria', 'parcial', 'esperando_aprobacion', 'pendiente', 'bloqueada'].includes(fase.estado)) return;
  return fase.mision ?? fase.historial_misiones?.at(-1);
}

function faseDetenida(fase: TareaObjetivo, evidencia?: EvidenciaFase) {
  return ['fallida', 'fallida_auditoria', 'bloqueada', 'parcial'].includes(fase.estado)
    || (fase.estado === 'esperando_aprobacion' && (/^(?:FAILED:|BLOCKED:|BLOQUEO:|SILENCIO:|CEREBRO_CUPOS_ESPERA:|Corrida interrumpida|Misión cancelada)/.test(fase.motivo)
      || ['FAILED', 'BLOCKED'].includes(evidencia?.status ?? '')));
}

export function fasePausadaAjustable(objetivo: ObjetivoPersistente, fase: TareaObjetivo) {
  return objetivo.pausado && !objetivo.cancelado && !objetivo.vencido && fase.estado === 'pendiente';
}

export function botonesReintento(objetivo: ObjetivoPersistente, fase: TareaObjetivo, evidencia?: EvidenciaFase) {
  if (objetivo.cancelado || objetivo.vencido || fase.integrada_en || fase.motivo.startsWith('CEREBRO_PREGUNTA')) return [];
  const politica = objetivo.politica;
  const variante = fase.variante ?? 0;
  const sinSustituto = variante >= politica.sustituciones || variante + 1 >= (fase.agentes?.length ?? 0);
  const agotados = fase.intentos >= politica.intentos_totales || fase.intento_concedido === fase.intentos
    || (sinSustituto && fase.intentos_agente >= politica.intentos_por_agente);
  const espera = fase.estado === 'esperando_aprobacion';
  const bloqueada = fase.estado === 'bloqueada' || espera;
  const autorizacionAgotada = bloqueada && (agotados
    || /No quedan intentos autorizados para esta fase|^Intentos del agente agotados/.test(fase.motivo));
  const interrumpida = espera && (/^(Corrida interrumpida|Misión cancelada por el operador|SILENCIO:|CEREBRO_CUPOS_ESPERA:)/.test(fase.motivo)
    || fase.checkpoint);
  if (!faseDetenida(fase, evidencia) && !autorizacionAgotada && !interrumpida) return [];
  if (fase.estado === 'bloqueada' && !fase.motivo && !autorizacionAgotada) return [];

  const botones: Array<{ accion: 'reanudar' | 'reintentar' | 'desdeCero'; texto: string; principal: boolean; deshabilitado: boolean }> = [
    { accion: 'reintentar', texto: 'Continuar', principal: true, deshabilitado: false },
    { accion: 'desdeCero', texto: 'Empezar de cero', principal: false, deshabilitado: false },
  ];
  return botones;
}

export function presentarFase(objetivo: ObjetivoPersistente, fase: TareaObjetivo, gestionar: boolean, evidencia?: EvidenciaFase) {
  const decision = decidirAccionesFase(objetivo, fase, gestionar);
  const detenida = corridaDetenida(fase);
  const tieneCorrida = Boolean(fase.mision || fase.historial_misiones?.length);
  const incompleta = fase.estado === 'auditoria_incompleta';
  const rechazo = fase.estado === 'fallida_auditoria';
  const errorPruebas = /\bTESTS_EXEC_FAILED\b/.test(fase.motivo);
  const diagnosticoPruebas = fase.diagnostico === 'pruebas' || errorPruebas || /\bTESTS_REQUIRED_FOR_PASS\b/.test(fase.motivo);
  const vigente = !objetivo.cancelado && !objetivo.vencido;
  const detenidaPorFallo = faseDetenida(fase, evidencia);
  const reintento = gestionar ? botonesReintento(objetivo, fase, evidencia) : [];
  const descartada = fase.estado === 'descartada';
  // Una fase descartada sin archivos cambiados no tiene cambios que ver.
  const sinCambios = descartada && !evidencia?.changed_files?.length;
  const accion: Exclude<typeof decision.principal, 'actividad'> | 'reauditar' | 'reanudar' | 'reintentar' | 'cambios' = incompleta && vigente ? 'reauditar'
    : reintento.length ? 'reintentar'
    : decision.confirmarBase && decision.principal === 'continuar' && !decision.deshabilitada ? 'confirmarBase'
    : decision.principal && decision.principal !== 'actividad' ? decision.principal
    : tieneCorrida && !sinCambios ? 'cambios' : null;
  const automatica = ejecucionAutomatica(objetivo);
  const esperaCuota = fase.estado === 'pendiente' ? fase.espera_cuota ?? null : null;
  const esperaDecision = !detenidaPorFallo && !automatica && !esperaCuota && (fase.estado === 'esperando_aprobacion' || decision.principal === 'continuar');
  const estado = esperaCuota ? 'Esperando cuota'
    : detenidaPorFallo && fase.estado === 'esperando_aprobacion' ? 'Detenida'
    : decision.basePendienteLegada ? 'Pendiente'
    : automatica && fase.estado === 'esperando_aprobacion' && fase.motivo.startsWith('BLOQUEO:') ? 'Bloqueada'
    : esperaDecision ? 'Esperando tu decisión'
    : fase.estado === 'verificada' ? 'Verificada'
    : fase.estado === 'en_curso' ? 'En curso'
    : rechazo ? 'Fallida'
    : etiquetaEstadoTarea(fase.estado);
  let resumen = motivoLegible(fase.motivo) || decision.motivo;
  if (fase.motivo.startsWith('Se agotó el presupuesto de invocaciones del proyecto.')) {
    resumen = fase.motivo;
  } else if (fase.motivo.includes('no se pudo continuar desde el trabajo guardado')) {
    resumen = /La base cambió/.test(fase.motivo)
      ? 'El proyecto está en otra rama o se reescribió su historia, y el trabajo guardado parte de un commit que ya no está. El respaldo sigue disponible. Vuelve a la rama original para continuar, o elige «Empezar de cero».'
      : 'No se pudo continuar desde el trabajo guardado. El respaldo sigue disponible. Puedes elegir «Empezar de cero».';
  } else if (esperaCuota) {
    resumen = mensajeEsperaCuota(esperaCuota);
  } else if (descartada) {
    const generico = ['', 'Hay información adicional sobre esta fase.', 'No se pudo completar la fase.'];
    const ultimo = tieneCorrida ? detalleFalloFase(fase.motivo, evidencia?.error) : '';
    resumen = generico.includes(ultimo) ? '' : `Último intento: ${ultimo}`;
  } else if (incompleta) {
    const historica = !pruebasDeAuditoriaConfirmadas(fase.motivo);
    const archivos = fase.motivo.match(/(\d+) archivos?\b/)?.[1] ?? evidencia?.changed_files.length;
    const causa = /AUDIT_DIFF_TRUNCADO/.test(fase.motivo) ? ' porque el cambio supera el tamaño permitido'
      : /AUDIT_BUDGET_EXHAUSTED|max_provider_invocations/.test(fase.motivo) ? ' porque se agotaron las invocaciones de revisión' : '';
    const conteo = Number(archivos) === 1 ? ' Se registró 1 archivo.'
      : Number(archivos) > 1 ? ` Se registraron ${archivos} archivos.` : '';
    resumen = historica ? `La revisión quedó incompleta${causa}.${conteo} El resultado de las pruebas no quedó confirmado.`
      : `La implementación y las pruebas terminaron correctamente. La revisión quedó incompleta${causa}.${conteo}`;
  } else if (rechazo) {
    resumen = detalleFalloFase(fase.motivo, evidencia?.error) || 'El auditor rechazó los cambios.';
  } else if (diagnosticoPruebas && (fase.estado === 'fallida' || fase.estado === 'esperando_aprobacion')) {
    const titular = errorPruebas ? 'No se pudieron ejecutar las pruebas.' : 'Las pruebas fallaron.';
    const causa = evidencia?.error ? detalleFalloFase('', evidencia.error) : motivoLegible(fase.motivo);
    const generico = ['', titular, 'No se pudo completar la fase.', 'Hay información adicional sobre esta fase.'];
    resumen = generico.includes(causa) ? titular : `${titular} ${causa}`;
  } else if (fase.motivo.startsWith('CEREBRO_CUPOS_ESPERA:')) {
    resumen = motivoLegible(fase.motivo);
  } else if (fase.estado === 'fallida' || fase.estado === 'bloqueada' || /^FAILED:/.test(fase.motivo) ||
    (corridaParaDiagnostico(fase) && evidencia?.status === 'FAILED' && evidencia.error)) {
    resumen = detalleFalloFase(fase.motivo, evidencia?.error) || resumen;
  } else if (esperaDecision) {
    resumen = fase.motivo.startsWith('BLOQUEO:') ? detalleFalloFase(fase.motivo, evidencia?.error) : decision.motivo;
  } else if (fase.estado === 'verificada') {
    resumen = fase.integrada_en ? decision.motivo
      : fase.motivo.startsWith('INTEGRACION_CAMBIOS_LOCALES:') ? decision.motivo
      : decision.porIntegrar ? 'Las pruebas y la auditoría pasaron. Falta integrar los cambios.'
      : 'La fase pasó las pruebas y la auditoría.';
    if (fase.motivo.startsWith('CONFLICTO_INTEGRACION')) resumen = 'La fase fue verificada. Sus cambios tienen conflictos con la rama base.';
  } else if (decision.basePendienteLegada || (automatica && fase.estado === 'pendiente') || fase.estado === 'en_curso' || objetivo.cancelado || objetivo.vencido ||
    decision.confirmarBase || decision.deshabilitada) {
    resumen = decision.motivo;
  }
  const porQue = causaNoCompletada(fase, evidencia);
  const reparacion = (evidencia?.error || fase.motivo).match(/La reparación no cambió nada: el problema sigue[^\n]*/)?.[0];
  return {
    ...decision, accion, detenida, detenidaPorFallo, reintento, esperaDecision, estado,
    resumen: reparacion ?? resumen, porQue: reparacion ? undefined : porQue,
    titulo: extractoConsigna(fase.criterio ?? '').extracto || 'Sin consigna registrada',
  };
}

export function pasosRegistrados(evidencia?: EvidenciaFase) {
  return (evidencia?.receipts ?? []).map((recibo, id) => ({
    id,
    agente: leerAgenteTraza(`${recibo.agent} · ${recibo.role}`),
    resumen: 'Invocación del agente',
    duracion: recibo.start_ms != null && recibo.end_ms != null ? Math.max(0, recibo.end_ms - recibo.start_ms) : undefined,
    estado: recibo.exit_code === 0 ? 'Terminó' : 'Falló',
  }));
}

/** Distingue una corrida interrumpida de un trabajador que sigue activo en el motor. */
export function trabajoFase(estado: TareaObjetivo['estado'], trabajando: boolean | null) {
  if (estado !== 'en_curso' || trabajando === null) return null;
  return trabajando
    ? null
    : { interrumpida: true, estado: 'Interrumpida', resumen: 'La corrida se interrumpió. Recupera la fase para decidir si continúa.' };
}
