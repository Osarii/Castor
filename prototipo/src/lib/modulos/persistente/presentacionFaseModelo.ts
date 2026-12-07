import type { EvidenciaFase, ObjetivoPersistente, TareaObjetivo } from './contrato';
import { decidirAccionesFase, extractoConsigna } from './accionesFaseModelo';
import { pruebasDeAuditoriaConfirmadas } from './auditoriaModelo';
import { corridaDetenida } from './corridaDetenida';
import { etiquetaEstadoTarea } from './modelo';
import { motivoLegible } from '../proyecto/tableroModelo';
import { leerAgenteTraza } from './trazaAgente';

export function presentarFase(objetivo: ObjetivoPersistente, fase: TareaObjetivo, gestionar: boolean, evidencia?: EvidenciaFase) {
  const decision = decidirAccionesFase(objetivo, fase, gestionar);
  const detenida = corridaDetenida(fase);
  const tieneCorrida = Boolean(fase.mision || fase.historial_misiones?.length);
  const incompleta = fase.estado === 'auditoria_incompleta';
  const rechazo = fase.estado === 'fallida_auditoria';
  const errorPruebas = /\bTESTS_EXEC_FAILED\b/.test(fase.motivo);
  const diagnosticoPruebas = fase.diagnostico === 'pruebas' || errorPruebas || /\bTESTS_REQUIRED_FOR_PASS\b/.test(fase.motivo);
  const vigente = !objetivo.cancelado && !objetivo.vencido;
  const accion: Exclude<typeof decision.principal, 'actividad'> | 'reauditar' | 'reanudar' | 'cambios' = incompleta && vigente ? 'reauditar'
    : detenida && vigente ? 'reanudar'
    : decision.confirmarBase && decision.principal === 'continuar' && !decision.deshabilitada ? 'confirmarBase'
    : decision.principal && decision.principal !== 'actividad' ? decision.principal
    : tieneCorrida ? 'cambios' : null;
  const esperaDecision = fase.estado === 'esperando_aprobacion' || decision.principal === 'continuar';
  const estado = esperaDecision ? 'Esperando tu decisión'
    : fase.estado === 'verificada' ? 'Verificada'
    : fase.estado === 'en_curso' ? 'En curso'
    : rechazo ? 'Fallida'
    : etiquetaEstadoTarea(fase.estado);
  let resumen = motivoLegible(fase.motivo) || decision.motivo;
  if (incompleta) {
    const historica = !pruebasDeAuditoriaConfirmadas(fase.motivo);
    const archivos = fase.motivo.match(/(\d+) archivos?\b/)?.[1] ?? evidencia?.changed_files.length;
    const causa = /AUDIT_DIFF_TRUNCADO/.test(fase.motivo) ? ' porque el cambio supera el tamaño permitido'
      : /AUDIT_BUDGET_EXHAUSTED|max_provider_invocations/.test(fase.motivo) ? ' porque se agotaron las invocaciones de revisión' : '';
    const conteo = Number(archivos) === 1 ? ' Se registró 1 archivo.'
      : Number(archivos) > 1 ? ` Se registraron ${archivos} archivos.` : '';
    resumen = historica ? `La revisión quedó incompleta${causa}.${conteo} El resultado de las pruebas no quedó confirmado.`
      : `La implementación y las pruebas terminaron correctamente. La revisión quedó incompleta${causa}.${conteo}`;
  } else if (rechazo) {
    resumen = 'El auditor rechazó los cambios. Consulta el motivo en Evidencia.';
  } else if (diagnosticoPruebas && (fase.estado === 'fallida' || fase.estado === 'esperando_aprobacion')) {
    resumen = errorPruebas
      ? 'No se pudieron ejecutar las pruebas. Consulta el diagnóstico en Evidencia.'
      : 'Las pruebas fallaron. Revisa los cambios y el diagnóstico en Evidencia.';
  } else if (fase.estado === 'verificada') {
    resumen = fase.integrada_en ? decision.motivo
      : decision.porIntegrar ? 'Las pruebas y la auditoría pasaron. Falta integrar los cambios.'
      : 'La fase pasó las pruebas y la auditoría.';
    if (fase.motivo.startsWith('CONFLICTO_INTEGRACION')) resumen = 'La fase fue verificada. Sus cambios tienen conflictos con la rama base.';
  } else if (fase.estado === 'en_curso' || objetivo.cancelado || objetivo.vencido ||
    decision.confirmarBase || decision.deshabilitada) {
    resumen = decision.motivo;
  }
  return {
    ...decision, accion, detenida, esperaDecision, estado, resumen,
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
