import { mkdir } from 'node:fs/promises';

const version = Bun.argv[2];
const notas = Bun.argv[3];
if (!version || !/^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$/.test(version) || !notas?.trim()) {
  throw new Error('Uso: bun movil-tauri/preparar-version.ts <versión mayor.menor.parche> "<notas>"');
}

const configuracion = new URL('./tauri.conf.json', import.meta.url);
const cargo = new URL('./Cargo.toml', import.meta.url);
const datos = JSON.parse(await Bun.file(configuracion).text());
const toml = await Bun.file(cargo).text();
if (!/^version = "[^"]+"/m.test(toml)) throw new Error('Cargo.toml no tiene versión');
datos.version = version;
await Bun.write(configuracion, `${JSON.stringify(datos, null, 2)}\n`);
await Bun.write(cargo, toml.replace(/^version = "[^"]+"/m, `version = "${version}"`));
await mkdir(new URL('./gen/publicar/', import.meta.url), { recursive: true });
await Bun.write(new URL('./gen/publicar/movil.json', import.meta.url),
  `${JSON.stringify({ version, archivo: `quimera-${version}.apk`, notas }, null, 2)}\n`);
console.log(`Preparada la versión ${version}. Falta compilar y firmar el APK.`);

