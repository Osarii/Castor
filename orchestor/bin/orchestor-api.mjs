#!/usr/bin/env node
// ORCHESTOR B3 local API + built frontend, bound to 127.0.0.1 only.
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createApi } from '../server/app.mjs';
import { isLoopbackAddress, localOperatorBypass, operatorCode } from '../server/security.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const port = Number(process.env.ORCHESTOR_API_PORT ?? 4317);
const devPort = Number(process.env.ORCHESTOR_DEV_PORT ?? 5173);
if (!Number.isInteger(port) || port < 1024 || port > 65535 || !Number.isInteger(devPort) || devPort < 1024 || devPort > 65535) throw new Error('ORCH_M05B3_PORT');
const dataDir = resolve(process.env.ORCHESTOR_DATA_DIR ?? join(root, '.data'));
const bindAddress = '127.0.0.1';
// Explicit local test opt-in (refused unless the bind address is loopback): no operator code for this process.
const operatorBypass = localOperatorBypass(process.env, bindAddress);
const { code: pairingCode, chosen: operatorChosen } = operatorCode();
const allowedOrigins = [port, devPort].flatMap(p => [`http://127.0.0.1:${p}`, `http://localhost:${p}`]);
const { server, store, shutdown } = createApi({ dataDir, allowedOrigins, pairingCode, operatorBypass, staticDir: join(root, 'frontend', 'dist') });

server.listen(port, bindAddress, () => {
  // Fail closed if the socket is not actually on loopback while the operator code is disabled.
  if (operatorBypass && !isLoopbackAddress(server.address()?.address)) { process.stderr.write('ORCHESTOR_LOCAL_NO_OPERATOR_CODE_REQUIRES_LOOPBACK\n'); shutdown().finally(() => process.exit(1)); return; }
  process.stdout.write([
    `ORCHESTOR B3 API  http://127.0.0.1:${port}  (loopback only)`,
    `Datos locales     ${dataDir}`,
    operatorBypass ? 'Código operador   DESACTIVADO (ORCHESTOR_LOCAL_NO_OPERATOR_CODE=1, solo loopback; pruebas locales)' : operatorChosen ? 'Código operador   el definido en ORCHESTOR_OPERATOR_CODE (no se muestra)' : `Código operador   ${pairingCode}   (solo para aprobar planes / preparar tareas)`,
    'Inferencia de proveedores: depende de la comprobación de aislamiento (ver estado en la interfaz).',
    ...(store.legacySessions ? [`Sesiones v1 sin propietario: ${store.legacySessions} (conservadas en disco, inaccesibles desde la API)`] : []),
    '',
  ].join('\n'));
});
let stopping = false;
for (const signal of ['SIGINT', 'SIGTERM']) process.on(signal, () => { if (stopping) return; stopping = true; shutdown().finally(() => process.exit(0)); });
