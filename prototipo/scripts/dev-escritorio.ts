import { join } from 'node:path';
import { identidadLocal, variableRunner } from './firmaMacModelo';

// Con la misma firma en cada compilación, macOS recuerda el permiso del llavero.
const env = { ...process.env };
const identidad = identidadLocal(env);
if (identidad) {
  env.QUIMERA_FIRMA = identidad;
  env[variableRunner(process.arch)] = join(import.meta.dir, 'firmar-y-abrir.sh');
}

const dev = Bun.spawn([process.execPath, '--bun', 'tauri', 'dev', ...Bun.argv.slice(2)], {
  env, stdin: 'inherit', stdout: 'inherit', stderr: 'inherit',
});
process.exitCode = await dev.exited;
