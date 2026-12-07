import { identidadQuimera } from './firmaMacModelo';

const env = { ...process.env };
if (process.platform === 'darwin' && !env.APPLE_SIGNING_IDENTITY && !env.APPLE_CERTIFICATE) {
  const resultado = Bun.spawnSync(['/usr/bin/security', 'find-identity', '-v', '-p', 'codesigning']);
  const identidad = resultado.success ? identidadQuimera(resultado.stdout.toString()) : undefined;
  if (identidad) env.APPLE_SIGNING_IDENTITY = identidad;
  else delete env.APPLE_SIGNING_IDENTITY;
}

const build = Bun.spawn([process.execPath, '--bun', 'tauri', 'build', ...Bun.argv.slice(2)], {
  env, stdin: 'inherit', stdout: 'inherit', stderr: 'inherit',
});
process.exitCode = await build.exited;
