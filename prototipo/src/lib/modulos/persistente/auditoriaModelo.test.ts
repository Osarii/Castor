import { expect, test } from 'bun:test';
import { detalleAuditoria, faseConAuditoriaIncompleta, medidasAuditoria, pruebasDeAuditoriaConfirmadas, tituloAuditoriaIncompleta } from './auditoriaModelo';

test('solo una auditoría incompleta ofrece reauditar', () => {
  const fases = [{ estado: 'fallida' }, { estado: 'fallida_auditoria' }, { estado: 'auditoria_incompleta' }] as const;
  expect(faseConAuditoriaIncompleta(fases)).toBe(fases[2]);
  expect(faseConAuditoriaIncompleta(fases.slice(0, 2))).toBeUndefined();
});

test('conserva las cifras y el motivo de la evidencia histórica', () => {
  expect(detalleAuditoria('BLOCKED: AUDIT_DIFF_TRUNCADO: 245116 caracteres en 51 archivos.')).toBe('245116 caracteres en 51 archivos.');
  expect(detalleAuditoria('AUDIT_INCOMPLETE: 320000 caracteres en 50 archivos, 10 lotes.')).toBe('320000 caracteres en 50 archivos, 10 lotes.');
});

test('la evidencia histórica de tamaño no afirma que las pruebas pasaron', () => {
  expect(pruebasDeAuditoriaConfirmadas('BLOCKED: AUDIT_DIFF_TRUNCADO: 110000 caracteres')).toBe(false);
  expect(pruebasDeAuditoriaConfirmadas('AUDIT_INCOMPLETE: faltan 3 lotes')).toBe(true);
});

test('el título distingue el límite de tamaño de una revisión sin confirmar', () => {
  expect(tituloAuditoriaIncompleta('320000 caracteres en 50 archivos, 10 lotes.')).toBe('Auditoría incompleta: el cambio es grande');
  expect(tituloAuditoriaIncompleta('101 caracteres en 1 archivo, 1 lotes. El auditor no confirmó la revisión.')).toBe('Auditoría incompleta');
});

test('las filas compactas muestran las cifras que registró el motor', () => {
  expect(medidasAuditoria('AUDIT_INCOMPLETE: 320000 caracteres en 50 archivos, 10 lotes.')).toBe('320000 caracteres en 50 archivos, 10 lotes');
  expect(medidasAuditoria('el diff tenía 277420 caracteres y fue truncado')).toBe('277420 caracteres');
  expect(medidasAuditoria('No se pudo abrir el candidato')).toBe('');
});
