import { expect, test } from 'bun:test';
import { auditoriaLegible, detalleFalloFase, falloTrazaLegible, registrosFase, textoHumano, usoLegible } from './textoHumanoModelo';

test('explica el puerto de pruebas sin mostrar el registro crudo', () => {
  const crudo = 'TESTS_REQUIRED_FOR_PASS: bun test\nEADDRINUSE: Failed to start server. Is port 0 in use? /private/tmp/copia/tests/arranque.test.ts:12';
  const esperado = 'Las pruebas intentaron abrir un puerto y el entorno no lo permitió.';
  expect(textoHumano(crudo).mensaje).toBe(esperado);
  expect(detalleFalloFase('TESTS_REQUIRED_FOR_PASS', crudo)).toBe(esperado);
  expect(falloTrazaLegible(crudo)).toBe(esperado);
});

test('captura explica el comando seguro y distingue salida, puerto y tiempo', () => {
  for (const [causa, frase] of [['exit 7', 'terminó con código 7'], ['sin_puerto', 'sin abrir el puerto'], ['timeout', 'agotó el tiempo']]) {
    const registro = `ARRANQUE_FALLIDO: comando=bun --bun run dev; causa=${causa}; stderr: /private/tmp/secretos`;
    const texto = falloTrazaLegible(registro);
    expect(texto).toContain('«bun --bun run dev»');
    expect(texto).toContain(frase);
    expect(texto).not.toMatch(/stderr|private|secretos|ARRANQUE/);
  }
  expect(falloTrazaLegible('ARRANQUE_FALLIDO: comando=bun run dev; causa=timeout; Código de salida 143.')).toContain('agotó el tiempo');
  expect(falloTrazaLegible('ARRANQUE_FALLIDO: comando=bun run dev; causa=sin_puerto; causa=exit 3;')).toContain('código 3');
  expect(falloTrazaLegible('ARRANQUE_FALLIDO: comando=python3 -m uvicorn api:app --host 127.0.0.1 --port 8123; causa=exit 4;')).toContain('«python3 -m uvicorn api:app --host 127.0.0.1 --port 8123»');
});

test('conserva el hallazgo resumido de la reparación sin mostrar códigos internos', () => {
  const resumen = 'La reparación no cambió nada: el problema sigue. bun.lock no permite instalar las dependencias del proyecto.';
  expect(textoHumano(`BLOQUEO: BLOCKED: REPAIR_NO_CHANGES: ${resumen}`).mensaje).toBe(resumen);
  expect(detalleFalloFase(`BLOCKED: REPAIR_NO_CHANGES: ${resumen}`)).toBe(resumen);
  expect(textoHumano(resumen).mensaje).toBe(resumen);
});

test('traduce fallos conocidos sin mostrar códigos, comandos ni rutas', () => {
  const casos = [
    ['TEST_SANDBOX_CANARY_FAILED: exit=1 /tmp/traza', 'entorno de pruebas'],
    ['PREPARACION_FALLIDA: /tmp/proyecto', 'preparar las dependencias'],
    ['CANDIDATE_PATH_INVALID: AGENTS.md', 'validación de seguridad'],
    ['TESTS_COMMAND_EMPTY', 'comando de pruebas configurado'],
    ['Error: Cannot find package "playwright" imported from /Users/test', 'librería: Playwright'],
    ['zsh: command not found: vite', 'Falta un programa: vite'],
    ['exit=127 /bin/zsh', 'Falta un programa'],
    ['Could not resolve host /tmp/registro', 'No hubo acceso a internet'],
    ['ETIMEDOUT: /tmp/registro', 'Se agotó el tiempo de espera'],
    ['EACCES: permission denied /tmp/registro', 'El sistema denegó el permiso'],
    ['UNKNOWN_ERROR: /tmp/registro', 'Vuelve a intentarlo o revisa las dependencias'],
  ];
  for (const [registro, esperado] of casos) {
    const texto = falloTrazaLegible(registro);
    expect(texto).toContain(esperado);
    expect(texto).not.toMatch(/[/\\]|\b[A-Z]+_[A-Z_]+\b|exit=|127/);
  }
});

test('la fase fallida conserva el motivo y distingue problemas de instalación o de sesión', () => {
  expect(detalleFalloFase('FAILED: SUPERVISOR_PLAN_FAILED: El supervisor no entregó el resumen de arranque de la fase.'))
    .toBe('El agente no entregó el resumen de arranque de la fase.');
  expect(detalleFalloFase('FAILED: SUPERVISOR_PLAN_FAILED', 'CLAUDE_AUTH_FAILED: OAuth expired'))
    .toContain('Vuelve a iniciar sesión');
  expect(detalleFalloFase('FAILED: FALLO_NUEVO: El archivo de configuración no se pudo leer.'))
    .toBe('El archivo de configuración no se pudo leer.');
  expect(detalleFalloFase('FAILED: SUPERVISOR_PLAN_FAILED', 'sh: vite: command not found'))
    .toContain('Falta Vite');
  const cuota = "SUPERVISOR_EXIT_NONZERO: 1: stdout: {}; stderr: ; respuesta: You've hit your 5-hour limit · resets 6pm";
  expect(detalleFalloFase('FAILED: SUPERVISOR_PLAN_FAILED', cuota)).toContain('límite de uso');
  expect(textoHumano(cuota).mensaje).toContain('límite de uso');
  expect(detalleFalloFase('FAILED: SUPERVISOR_PLAN_FAILED', 'SUPERVISOR_EXIT_NONZERO: 1: stdout: {}; stderr: ; respuesta: No hay conexión'))
    .toBe('No hay conexión');
  expect(detalleFalloFase('FAILED: SUPERVISOR_PLAN_FAILED: SUPERVISOR_EXIT_NONZERO: 1: respuesta: No hay conexión; stderr: ; stdout: {}'))
    .toBe('No hay conexión');
  expect(registrosFase('error', ' error ', '', null, 'Corrida 123')).toEqual(['error', 'Corrida 123']);
});

test('el auditor explica el límite y conserva el registro completo', () => {
  const crudo = 'BLOCKED: AUDIT_DIFF_TRUNCADO: 220540 caracteres en 25 archivos';
  expect(textoHumano(crudo)).toEqual({ mensaje: 'La revisión no pudo revisar todo el cambio de 25 archivos. Puedes volver a auditar por partes.', tecnico: crudo });
  expect(textoHumano('BLOCK').mensaje).toContain('debes revisar');
  expect(textoHumano('Error opening /private/var/select/sh: Operation not permitted').mensaje).toContain('macOS');
  expect(textoHumano('NUEVO_CODIGO: detalle')).toEqual({ mensaje: 'No se pudo completar este paso. Vuelve a intentarlo.', tecnico: 'NUEVO_CODIGO: detalle' });
});

test('los tokens muestran entrada, caché y salida en cifras legibles', () => {
  const uso = { input_tokens: 7100000, cached_input_tokens: 6980000, output_tokens: 51000, cost_usd: 0.2 };
  expect(usoLegible(JSON.stringify({ type: 'turn.completed', usage: uso }))).toBe('7,1 M de entrada · 6,98 M desde caché · 51 mil de salida · costo 0,20 USD');
  expect(usoLegible('registro parcial')).toBe('');
});

test('la traza de auditoría conserva el veredicto y el conteo sin mostrar el JSON', () => {
  expect(auditoriaLegible(JSON.stringify({ verdict: 'REPAIR', reviewed_files: ['src/app.css'], findings: [{}] })))
    .toBe('La revisión pidió corregir los cambios antes de continuar. · 1 archivo revisado · 1 hallazgo');
});

test('la importación dice la causa real y cómo resolverla', () => {
  expect(falloTrazaLegible('No se pudo invocar al agente claude: CLAUDE_PRIVATE_SESSION_REQUIRED: genera un token')).toContain('claude setup-token');
  const sucio = 'Guarda los cambios del repositorio antes de continuar con el análisis: index.html.';
  expect(falloTrazaLegible(sucio)).toBe(sucio);
});
