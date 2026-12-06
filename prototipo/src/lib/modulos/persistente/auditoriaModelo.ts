import type { TareaObjetivo } from './contrato';

export function tituloAuditoriaIncompleta(motivo: string) {
  const lotes = Number(motivo.match(/(\d+) lotes/)?.[1] ?? 0);
  return /AUDIT_DIFF_TRUNCADO|AUDIT_BUDGET_EXHAUSTED|max_provider_invocations/.test(motivo) || lotes > 8
    ? 'Auditoría incompleta: el cambio es grande'
    : 'Auditoría incompleta';
}

export function faseConAuditoriaIncompleta<T extends Pick<TareaObjetivo, 'estado'>>(fases: readonly T[]) {
  return fases.find(fase => fase.estado === 'auditoria_incompleta');
}

export function detalleAuditoria(motivo: string) {
  return motivo.trim().replace(/^(?:(?:BLOCKED|AUDIT_INCOMPLETE|AUDIT_DIFF_TRUNCADO|AUDIT_BUDGET_EXHAUSTED):\s*)+/, '');
}

export function medidasAuditoria(motivo: string) {
  const cifras = motivo.match(/\d+ caracteres(?: en \d+ archivos?)?(?:, \d+ lotes?)?/);
  return cifras?.[0] ?? '';
}

export function pruebasDeAuditoriaConfirmadas(motivo: string) {
  return !/AUDIT_DIFF_TRUNCADO|AUDIT_BUDGET_EXHAUSTED/.test(motivo);
}
