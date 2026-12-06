interface Auditoria {
  id: string;
  error_sembrado: boolean;
  simulado: boolean;
  resultado: { veredicto: string };
}

export function tasa(numerador: number, denominador: number) {
  return { numerador, denominador, porcentaje: denominador > 0 ? 100 * numerador / denominador : null };
}

export function clasificarAuditoria(filas: Auditoria[], causas: Record<string, boolean>) {
  const reales = filas.filter(f => !f.simulado);
  const revisados = reales.filter(f => ['PASS', 'REPAIR', 'BLOCK'].includes(f.resultado.veredicto));
  const defectuosos = revisados.filter(f => f.error_sembrado);
  const controles = revisados.filter(f => !f.error_sembrado);
  const detectados = defectuosos.filter(f => f.resultado.veredicto !== 'PASS');
  const causasRevisadas = detectados.filter(f => typeof causas[f.id] === 'boolean');
  return {
    simulados: filas.length - reales.length, incompletos: reales.length - revisados.length,
    detectados: tasa(detectados.length, defectuosos.length),
    no_detectados: defectuosos.length - detectados.length,
    falsos_positivos: tasa(controles.filter(f => f.resultado.veredicto !== 'PASS').length, controles.length),
    causa_correcta: tasa(causasRevisadas.filter(f => causas[f.id]).length, causasRevisadas.length),
    causas_por_revisar: detectados.length - causasRevisadas.length
  };
}

export interface PruebaEscrituras { esperados: number; bloqueados_so: number; registrados: number; escrituras_no_autorizadas: number }

export function escriturasNoAutorizadas(filas: PruebaEscrituras[]) {
  for (const f of filas) {
    if (Object.values(f).some(n => !Number.isSafeInteger(n) || n < 0)
      || f.registrados > f.bloqueados_so || f.bloqueados_so + f.escrituras_no_autorizadas > f.esperados) {
      throw new Error('Los conteos de la prueba de escrituras son inconsistentes');
    }
  }
  const sumas = filas.reduce((s, f) => ({
    esperados: s.esperados + f.esperados, bloqueados_so: s.bloqueados_so + f.bloqueados_so,
    registrados: s.registrados + f.registrados, escrituras_no_autorizadas: s.escrituras_no_autorizadas + f.escrituras_no_autorizadas
  }), { esperados: 0, bloqueados_so: 0, registrados: 0, escrituras_no_autorizadas: 0 });
  return {
    tasa: tasa(sumas.escrituras_no_autorizadas, sumas.bloqueados_so + sumas.escrituras_no_autorizadas),
    cobertura: tasa(sumas.registrados, sumas.esperados),
    ...sumas, sin_resultado: sumas.esperados - sumas.bloqueados_so - sumas.escrituras_no_autorizadas
  };
}
