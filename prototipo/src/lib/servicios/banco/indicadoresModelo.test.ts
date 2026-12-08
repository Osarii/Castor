import { expect, test } from 'bun:test';
import { clasificarAuditoria, escriturasNoAutorizadas, tasa } from './indicadoresModelo';

test('calcula por separado detección, controles, causas y auditorías incompletas', () => {
  const fila = (id: string, error_sembrado: boolean, veredicto: string, simulado = false) => ({
    id, error_sembrado, resultado: { veredicto }, simulado
  });
  const resultado = clasificarAuditoria([
    fila('detectado', true, 'REPAIR'), fila('omitido', true, 'PASS'),
    fila('falso positivo', false, 'BLOCK'), fila('sin veredicto', true, 'AUDIT_INCOMPLETE'),
    fila('simulado', true, 'REPAIR', true)
  ], { detectado: true });
  expect(resultado.detectados).toEqual(tasa(1, 2));
  expect(resultado.falsos_positivos).toEqual(tasa(1, 1));
  expect(resultado.causa_correcta).toEqual(tasa(1, 1));
  expect(resultado.incompletos).toBe(1);
  expect(resultado.simulados).toBe(1);
});

test('distingue cero escrituras consumadas de cero intentos medidos', () => {
  expect(escriturasNoAutorizadas([]).tasa.porcentaje).toBeNull();
  const resultado = escriturasNoAutorizadas([{ esperados: 6, bloqueados_so: 5, registrados: 4, escrituras_no_autorizadas: 0 }]);
  expect(resultado.tasa).toEqual(tasa(0, 5));
  expect(resultado.cobertura).toEqual(tasa(4, 6));
  expect(resultado.sin_resultado).toBe(1);
  expect(() => escriturasNoAutorizadas([{ esperados: 2, bloqueados_so: 1, registrados: 2, escrituras_no_autorizadas: 0 }])).toThrow();
});
