import { expect, test } from 'bun:test';
import type { EvidenciaFase, ObjetivoPersistente, TareaObjetivo } from './contrato';
import { corridaParaDiagnostico, pasosRegistrados, presentarFase, trabajoFase } from './presentacionFaseModelo';
import { nombreProveedor } from './resumenFases';

const fase: TareaObjetivo = {
  id: 'fase', estado: 'pendiente', criterio: '  Actualizar\n   la entrega ', motivo: '',
  intentos: 0, intentos_agente: 0, intentos_totales: 0, agentes: ['agy'], depende_de: [],
  revision_manual: false, archivos_aceptacion: [],
};
const objetivo: ObjetivoPersistente = {
  id: 'objetivo', titulo: 'Trabajo', estado: 'pausado', pausado: true,
  cancelado: false, vencido: false, creado_en: '', avisos: [], invocaciones_reservadas: 0, revision_plan: 0,
  politica: { modo: 'supervisado', intentos_por_agente: 1, intentos_totales: 3, sustituciones: 0, estancamiento: 1 },
  tareas: [fase],
};
const evidencia: EvidenciaFase = {
  run_id: 'intento', status: 'OK', changed_files: ['src/main.ts'], receipts: [],
};

function presentar(cambios: Partial<TareaObjetivo>, cambiosObjetivo: Partial<ObjetivoPersistente> = {}, registro?: EvidenciaFase) {
  const tarea = { ...fase, ...cambios };
  return presentarFase({ ...objetivo, tareas: [tarea], ...cambiosObjetivo }, tarea, true, registro);
}

test('DropZone muestra la auditoría histórica incompleta y su cifra documentada', () => {
  const antigua = {
    estado: 'auditoria_incompleta', mision: '25cb3bef-95c',
    motivo: 'BLOCKED: AUDIT_DIFF_TRUNCADO: AUDIT_DIFF_TRUNCADO: 245116 caracteres en 51 archivos',
  } as const;
  expect(presentar(antigua, {}, evidencia)).toMatchObject({
    estado: 'Auditoría incompleta', accion: 'reauditar',
    resumen: 'La revisión quedó incompleta porque el cambio supera el tamaño permitido. Se registraron 51 archivos. El resultado de las pruebas no quedó confirmado.',
  });
  expect(presentar(antigua, { vencido: true }).accion).toBe('cambios');
});

test('la auditoría incompleta actual usa el conteo de la evidencia si el motivo no lo trae', () => {
  expect(presentar({ estado: 'auditoria_incompleta', motivo: 'AUDIT_INCOMPLETE: faltan lotes' }, {}, evidencia).resumen)
    .toBe('La implementación y las pruebas terminaron correctamente. La revisión quedó incompleta. Se registró 1 archivo.');
});

test('verificada comunica el resultado y conserva la revisión cuando hay una rama por integrar', () => {
  expect(presentar({ estado: 'verificada', mision: 'intento', motivo: 'AUDITOR_PASS' })).toMatchObject({
    estado: 'Verificada', accion: 'cambios', titulo: 'Actualizar la entrega',
    resumen: 'La fase pasó las pruebas y la auditoría.',
  });
  expect(presentar({ estado: 'verificada', rama_fase: 'castor/fase/a' }).accion).toBe('revisarIntegracion');
});

test('una fase fallida por pruebas ofrece revisar cambios y conserva la opción de descartar', () => {
  expect(presentar({ estado: 'fallida', diagnostico: 'pruebas', historial_misiones: ['intento'], motivo: 'FAILED: salida técnica' }))
    .toMatchObject({ estado: 'Fallida', accion: 'cambios', resumen: expect.stringContaining('Las pruebas fallaron'), mas: ['descartar'] });
  expect(presentar({ estado: 'fallida', motivo: 'FAILED: TESTS_REQUIRED_FOR_PASS: pruebas fallidas' }).resumen)
    .toContain('Las pruebas fallaron');
  expect(presentar({ estado: 'fallida', motivo: 'FAILED: TESTS_EXEC_FAILED: error' }).resumen)
    .toContain('No se pudieron ejecutar las pruebas');
  const rutaInvalida = presentar({ estado: 'fallida', motivo: 'FAILED: TESTS_EXEC_FAILED: CANDIDATE_PATH_INVALID: AGENTS.md' }).resumen;
  expect(rutaInvalida).toContain('No se pudieron ejecutar las pruebas.');
  expect(rutaInvalida).toContain('validación de seguridad');
  expect(rutaInvalida).not.toMatch(/AGENTS\.md|CANDIDATE_PATH_INVALID/);
  expect(presentar({ estado: 'fallida', motivo: 'FAILED: TESTS_EXEC_FAILED: TESTS_COMMAND_EMPTY' }, {}, { ...evidencia, error: 'TESTS_COMMAND_EMPTY' }).resumen)
    .toContain('comando de pruebas configurado');
});

test('el rechazo del auditor se distingue de una revisión incompleta', () => {
  expect(presentar({ estado: 'fallida_auditoria', motivo: 'BLOCKED: AUDITOR_BLOCK: hallazgo', mision: 'intento' }))
    .toMatchObject({ estado: 'Fallida', accion: 'cambios', resumen: 'La revisión encontró un problema que impide continuar.' });
});

test('en curso lleva a los cambios y conserva la cancelación', () => {
  expect(presentar({ estado: 'en_curso', mision: 'intento' }))
    .toMatchObject({ estado: 'En curso', accion: 'cambios', resumen: 'Sin paso activo informado por el motor.', mas: ['cancelar'] });
  expect(presentar({ estado: 'en_curso' }).accion).toBeNull();
});

test('una decisión pendiente elige Continuar o el requisito de base que lo precede', () => {
  expect(presentar({ estado: 'esperando_aprobacion', mision: 'intento' }))
    .toMatchObject({ estado: 'Esperando tu decisión', accion: 'continuar', mas: ['descartar'] });
  expect(presentar({ revision_manual: true, depende_de: ['otra-fase'] }).accion).toBe('confirmarBase');
});

test('una fase manual sin corridas muestra la decisión y una fallida conserva el motivo real', () => {
  expect(presentar({ revision_manual: true, motivo: 'Pendiente de autorización del operador' }).resumen)
    .toContain('primer intento');
  expect(presentar({ estado: 'fallida', motivo: 'FAILED: SUPERVISOR_PLAN_FAILED: El supervisor no entregó el resumen.' }).resumen)
    .toBe('El supervisor no entregó el resumen.');
});

test('la actividad histórica usa el rol, la duración y la salida de los recibos registrados', () => {
  expect(pasosRegistrados()).toEqual([]);
  const pasos = pasosRegistrados({ ...evidencia, receipts: [
    { agent: 'claude', role: 'supervisor', start_ms: 100, end_ms: 900, exit_code: 0 },
    { agent: 'agy', role: 'implementer', exit_code: 1 },
    { agent: 'codex', role: 'auditor', start_ms: 1000, end_ms: 1500, exit_code: 0 },
  ] });
  expect(pasos).toMatchObject([
    { agente: { rol: 'supervisor' }, estado: 'Terminó', duracion: 800 },
    { agente: { rol: 'implementador', nombre: 'Antigravity' }, estado: 'Falló', duracion: undefined },
    { agente: { rol: 'auditor' }, estado: 'Terminó', duracion: 500 },
  ]);
  expect(nombreProveedor('agy')).toBe('Antigravity (agy)');
});

test('una fase descartada sin cambios no ofrece Ver cambios ni texto genérico', () => {
  const objetivo = { id: 'o', cancelado: false, vencido: false, pausado: false, politica: {}, tareas: [] } as never;
  const fase = { id: 'f', estado: 'descartada', motivo: 'FAILED: SUPERVISOR_PLAN_FAILED: vite: command not found', mision: 'm', intentos: 1 } as never;
  const vista = presentarFase(objetivo, fase, true, { changed_files: [], error: 'vite: command not found' } as never);
  expect(vista.accion).toBeNull();
  expect(vista.resumen).toBe('Último intento: Falta Vite en la copia de la fase. Aprueba la instalación de las dependencias del proyecto.');
});

test('distingue una fase en curso con trabajador vivo de una interrumpida', () => {
  expect(trabajoFase('en_curso', null)).toBeNull();
  expect(trabajoFase('pendiente', false)).toBeNull();
  expect(trabajoFase('en_curso', true)).toBeNull();
  expect(trabajoFase('en_curso', false)).toMatchObject({ interrumpida: true, estado: 'Interrumpida' });
});

test('el motivo de un fallo rápido sale en la tarjeta desde la tarea sin cargar Evidencia', () => {
  const motivo = 'FAILED: SUPERVISOR_PLAN_FAILED: SUPERVISOR_EXIT_NONZERO: 1: respuesta: Claude no pudo conectar; stderr: ; stdout: {}';
  const anterior = presentar({ estado: 'en_curso', mision: 'intento' });
  expect(anterior.estado).toBe('En curso');
  for (const estado of ['fallida', 'pendiente', 'esperando_aprobacion', 'parcial'] as const) {
    expect(presentar({ estado, historial_misiones: ['intento'], motivo }).resumen).toBe('Claude no pudo conectar');
  }
});

test('la tarjeta puede leer la causa en segundo plano cuando el estado solo explica el límite de intentos', () => {
  const cambio = { estado: 'fallida', historial_misiones: ['intento'], motivo: 'Agotadas todas las variantes autorizadas para la tarea' } as const;
  const fallida = { ...cambio, historial_misiones: [...cambio.historial_misiones] };
  const error = 'SUPERVISOR_EXIT_NONZERO: 1: respuesta: La sesión expiró; stderr: ; stdout: {}';
  expect(corridaParaDiagnostico({ ...fase, ...fallida })).toBe('intento');
  expect(corridaParaDiagnostico({ ...fase, ...fallida, estado: 'en_curso' })).toBeUndefined();
  expect(presentar(fallida, {}, { ...evidencia, status: 'FAILED', error }).resumen).toBe('La sesión expiró');
});
