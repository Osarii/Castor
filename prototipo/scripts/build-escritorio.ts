import { identidadLocal } from './firmaMacModelo';

const env = { ...process.env };
if (process.platform === 'darwin' && !env.APPLE_SIGNING_IDENTITY && !env.APPLE_CERTIFICATE) {
  const identidad = identidadLocal(env);
  if (identidad) env.APPLE_SIGNING_IDENTITY = identidad;
  else delete env.APPLE_SIGNING_IDENTITY;
}

const build = Bun.spawn([process.execPath, '--bun', 'tauri', 'build', ...Bun.argv.slice(2)], {
  env, stdin: 'inherit', stdout: 'inherit', stderr: 'inherit',
});
process.exitCode = await build.exited;
