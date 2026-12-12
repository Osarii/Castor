import { expect, test } from 'bun:test';

test('el puerto denegado explica la causa aunque haya nombre de prueba', () => {
  const fallo = clasificarFallo({ comando: 'bun test', codigoSalida: 1,
    salida: 'error: EADDRINUSE: Failed to start server. Is port 0 in use?\n(fail) arranque\n1 fail' });
  expect(fallo.causa).toBe('Las pruebas intentaron abrir un puerto y el entorno no lo permitió.');
});
import { causaNoCompletada, clasificarFallo, redactarMotivoNominal } from './clasificadorFalloModelo';
import { presentarFase } from './presentacionFaseModelo';
import { agruparTrazaHumana } from './trazaHumanaModelo';
import { decisionTarea } from '../proyecto/tareaInterior';
import type { EvidenciaFase, ObjetivoPersistente, TareaObjetivo } from './contrato';
import type { SpanTraza } from './trazaModelo';

const faseBase: TareaObjetivo = {
  id: 'fase-1', estado: 'fallida', criterio: 'Conectar el adaptador HTTP', motivo: '',
  intentos: 1, intentos_agente: 1, intentos_totales: 3, agentes: ['codex'], depende_de: [],
  revision_manual: false, archivos_aceptacion: [],
};

const objetivoBase: ObjetivoPersistente = {
  id: 'obj-1', titulo: 'Proyecto', estado: 'en_curso', pausado: false,
  cancelado: false, vencido: false, creado_en: '', avisos: [], invocaciones_reservadas: 0, revision_plan: 0,
  politica: { modo: 'autonomo_controlado', intentos_por_agente: 2, intentos_totales: 3, sustituciones: 1, estancamiento: 1 },
  tareas: [faseBase],
};

test('grep/rg sin coincidencias no es fallo y se marca como sin resultados', () => {
  const res = clasificarFallo({ comando: 'rg "no_existe" src/', codigoSalida: 1, salida: '' });
  expect(res.severidad).toBe('sin_resultados');
  expect(res.etiqueta).toBe('Sin resultados');
  expect(res.causa).toContain('no encontró coincidencias');
  expect(res.causa).toContain('no es un error real');

  const lectura = clasificarFallo({ comando: 'cat docs/inexistente.md', codigoSalida: 1, salida: 'cat: docs/inexistente.md: No such file or directory' });
  expect(lectura.severidad).toBe('sin_resultados');
  expect(lectura.causa).toContain('inexistente.md');
});

test('prueba fallida extrae el nombre de la prueba y la aserción', () => {
  const pytest = clasificarFallo({
    failedTestOutput: 'FAILED tests/test_app.py::test_entry_point_mounts_app_with_port - AssertionError: expected InMemoryPort, got HttpAdapter',
  });
  expect(pytest.severidad).toBe('fallo');
  expect(pytest.causa).toContain('test_entry_point_mounts_app_with_port');
  expect(pytest.causa).toContain('expected InMemoryPort, got HttpAdapter');

  const cargo = clasificarFallo({
    salida: 'test api::tests::valida_puerto ... FAILED\nthread panicked at src/api.rs:42:9:\nassertion `left == right` failed',
  });
  expect(cargo.causa).toContain('valida_puerto');
  expect(cargo.causa).toContain('assertion `left == right` failed');

  const bun = clasificarFallo({
    salida: '(fail) carga la portada [4.20ms]\nExpected: "Listo"\nReceived: "Error"',
  });
  expect(bun.causa).toContain('carga la portada');
  expect(bun.causa).toContain('esperaba "Listo" y recibió "Error"');
});

test('cuota muestra el proveedor y la hora de reinicio', () => {
  const fecha = new Date(2026, 5, 1, 6, 18, 0);
  const unix = Math.floor(fecha.getTime() / 1000);
  const desdeEspera = clasificarFallo({
    esperaCuota: { agente: 'codex', hasta_unix: unix, hora_conocida: true },
  });
  expect(desdeEspera.causa).toContain('Codex');
  expect(desdeEspera.causa).toContain('6:18');

  const desdeMensaje = clasificarFallo({
    motivo: "Codex: You've hit your 5-hour limit · resets 6:18pm",
  });
  expect(desdeMensaje.causa).toContain('Codex');
  expect(desdeMensaje.causa).toContain('6:18pm');
});

test('clasifica comando no encontrado, sandbox, red, tiempo agotado, alcance y conflicto de git', () => {
  expect(clasificarFallo({ salida: 'sh: vite: command not found' }).causa).toContain('Falta `vite`');
  expect(clasificarFallo({ salida: 'sandbox-exec: sandbox_apply: Operation not permitted' }).causa).toContain('sandbox');
  expect(clasificarFallo({ salida: 'curl: (6) Could not resolve host: api.ejemplo.com' }).causa).toContain('red');
  expect(clasificarFallo({ salida: 'ETIMEDOUT: request timed out' }).causa).toContain('tiempo de espera');
  expect(clasificarFallo({ motivo: 'SCOPE_VIOLATION: src/otro.ts' }).causa).toContain('fuera del alcance');
  expect(clasificarFallo({ motivo: 'CONFLICTO_INTEGRACION: merge conflict in src/app.ts' }).causa).toContain('conflicto de Git');
});

test('error desconocido muestra la primera línea útil del stderr real, nunca un texto genérico vacío', () => {
  const res = clasificarFallo({
    salida: '\n{"type":"error"}\nstderr:\nFATAL: la base de datos rechazó la conexión en el puerto 5432\n  at conectar (db.ts:14:5)',
  });
  expect(res.severidad).toBe('fallo');
  expect(res.causa).toBe('FATAL: la base de datos rechazó la conexión en el puerto 5432');
});

test('en la línea de tiempo, grep sin resultados y pasos reintentados se muestran en gris, no en rojo', () => {
  const agente = { nombre: 'Codex', rol: 'implementador' } as const;
  const spans: SpanTraza[] = [
    { id: 'etapa', label: 'Invocación del agente', kind: 'agent', agente, status: 'ok', start: 0, end: 3000 },
    { id: 'busq', parentId: 'etapa', label: 'Buscó', kind: 'tool', comando: 'rg "foo" src/', detail: 'código 1', salida: '', status: 'error', start: 100, end: 200 },
    { id: 'cmd1', parentId: 'etapa', label: 'Ejecutó comando', kind: 'tool', comando: 'bun run build', salida: 'Error de compilación temporal', status: 'error', start: 300, end: 400 },
    { id: 'cmd2', parentId: 'etapa', label: 'Ejecutó comando', kind: 'tool', comando: 'bun run build', salida: 'ok', status: 'ok', start: 500, end: 700 },
  ];
  const hitos = agruparTrazaHumana(spans, false);
  const busqueda = hitos.find(h => h.id.endsWith(':busqueda'));
  const compilacion = hitos.find(h => h.id.endsWith(':compilacion'));
  expect(busqueda?.status).toBe('ok');
  expect(busqueda?.severidadFallo).toBe('sin_resultados');
  expect(busqueda?.fallo).toContain('no encontró coincidencias');
  expect(compilacion?.status).toBe('ok');
  expect(compilacion?.severidadFallo).toBe('reintentado');
  expect(compilacion?.fallo).toContain('El agente reintentó y siguió');
});

test('la tarjeta de fase fallida y el aviso de Chat/Portada muestran «No se completó porque …»', () => {
  const evidencia: EvidenciaFase = {
    run_id: 'r1', status: 'FAILED', changed_files: [], receipts: [],
    extra: {
      failed_test_output: 'FAILED tests/test_entry.py::test_entry_point_mounts_app_with_port - AssertionError: espera puerto en memoria',
    },
  };
  const fase: TareaObjetivo = { ...faseBase, motivo: 'FAILED: TESTS_REQUIRED_FOR_PASS' };
  const objetivo: ObjetivoPersistente = { ...objetivoBase, tareas: [fase] };

  const vista = presentarFase(objetivo, fase, true, evidencia);
  expect(vista.porQue).toStartWith('No se completó porque ');
  expect(vista.porQue).toContain('test_entry_point_mounts_app_with_port');
  expect(vista.porQue).toContain('espera puerto en memoria');

  const decision = decisionTarea({ ...objetivo, tareas: [{ ...fase, motivo: 'FAILED: sh: vite: command not found' }] });
  expect(decision?.porQue).toStartWith('No se completó porque ');
  expect(decision?.porQue).toContain('vite');

  expect(causaNoCompletada({ ...fase, estado: 'verificada' })).toBeUndefined();
});

test('los motivos nominales del motor se redactan como oración después de «No se completó porque …»', () => {
  const casos: Array<[string, TareaObjetivo['estado'], string]> = [
    ['Misión cancelada por el operador', 'esperando_aprobacion', 'No se completó porque el operador canceló la misión.'],
    ['Fase cancelada por el operador', 'fallida', 'No se completó porque el operador canceló la fase.'],
    ['FAILED: RUN_CANCELLED: corrida cancelada por el operador', 'fallida', 'No se completó porque el operador canceló la corrida.'],
    ['Pregunta y tarea canceladas por el operador', 'bloqueada', 'No se completó porque el operador canceló la pregunta y la tarea.'],
    ['Tarea descartada por el operador. Se conserva su historial y evidencia previa.', 'fallida', 'No se completó porque el operador descartó la tarea.'],
    ['Corrida interrumpida por reinicio de la app', 'esperando_aprobacion', 'No se completó porque la corrida se interrumpió al reiniciarse la app.'],
    ['SILENCIO: Reinicio solicitado por el operador; x', 'esperando_aprobacion', 'No se completó porque el operador pidió reiniciar la corrida.'],
    ['Agotadas todas las variantes autorizadas para la tarea', 'bloqueada', 'No se completó porque se agotaron todas las variantes autorizadas para la tarea.'],
    ['Límite de fases por corrida alcanzado', 'bloqueada', 'No se completó porque se alcanzó el límite de fases por corrida.'],
    ['BLOQUEO: confirme una base Git que incluya las dependencias', 'bloqueada', 'No se completó porque falta confirmar una base Git que incluya las dependencias.'],
    ['FAILED: IMPLEMENTER_NONZERO_EXIT: Implementador codex salió con 1', 'fallida', 'No se completó porque Codex terminó con código de salida 1.'],
    ['BLOCKED: AUDIT_DIFF_TRUNCADO: 245116 caracteres en 51 archivos', 'bloqueada', 'No se completó porque los cambios de 51 archivos superan el tamaño que la revisión puede leer.'],
  ];
  for (const [motivo, estado, esperado] of casos) {
    expect(causaNoCompletada({ ...faseBase, estado, motivo })).toBe(esperado);
  }
  expect(redactarMotivoNominal('FAILED: TESTS_REQUIRED_FOR_PASS')).toBeUndefined();
});
