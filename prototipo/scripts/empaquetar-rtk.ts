import { chmod, mkdtemp, rename, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const version = 'v1.4.0';
const artefactos = {
  'aarch64-apple-darwin': ['tar.gz', 889513696, 'a8914701b8b7406924b48f2427e819c79fc6e0a56c7f4ef871301cf4fe1b56cc'],
  'x86_64-apple-darwin': ['tar.gz', 889513712, '30c5fb9f9a72008fc0b66788035157cce4d8ff27e8d48bc52ce135fdcc5a615e'],
  'x86_64-pc-windows-msvc': ['zip', 889513722, '21b784caca5ade58b7db59ef91cd57d6ba453fe16f4416d47351526b0f65ae37'],
} as const;

type Destino = keyof typeof artefactos;
const destino = process.env.TAURI_ENV_TARGET_TRIPLE ??
  (process.platform === 'darwin' ? `${process.arch === 'arm64' ? 'aarch64' : 'x86_64'}-apple-darwin`
    : process.platform === 'win32' && process.arch === 'x64' ? 'x86_64-pc-windows-msvc' : '');

async function extraer(ruta: string, entrada: string) {
  const tar = Bun.spawn(['tar', '-xOf', ruta, entrada], { stdout: 'pipe', stderr: 'inherit' });
  const contenido = await new Response(tar.stdout).arrayBuffer();
  if (await tar.exited !== 0 || !contenido.byteLength) throw new Error(`No se pudo extraer ${entrada}`);
  return contenido;
}

async function descargar(destino: Destino, temporal: string) {
  const [extension, id, esperado] = artefactos[destino];
  const nombre = `rtk-oss-${destino}.${extension}`;
  let respuesta = await fetch(`https://github.com/rtk-ai/rtk/releases/download/${version}/${nombre}`);
  if (!respuesta.ok) {
    respuesta = await fetch(`https://api.github.com/repos/rtk-ai/rtk/releases/assets/${id}`, {
      headers: { Accept: 'application/octet-stream' },
    });
  }
  if (!respuesta.ok) throw new Error(`Descarga de ${nombre}: HTTP ${respuesta.status}`);
  const contenido = await respuesta.arrayBuffer();
  if (Bun.SHA256.hash(contenido, 'hex') !== esperado) throw new Error(`SHA-256 inesperado: ${nombre}`);
  const archivo = join(temporal, nombre);
  await Bun.write(archivo, contenido);
  const binario = join(temporal, destino);
  await Bun.write(binario, await extraer(archivo, extension === 'zip' ? 'rtk.exe' : 'rtk'));
  return binario;
}

const recursos = new URL('../src-tauri/resources/rtk/', import.meta.url);
const binario = new URL('rtk', recursos);
if (!Object.hasOwn(artefactos, destino) && destino !== 'universal-apple-darwin') {
  // Evita incorporar un recurso generado para otro destino en una compilación posterior.
  await rm(binario, { force: true });
} else {
  const temporal = await mkdtemp(join(tmpdir(), 'quimera-empaquetar-rtk-'));
  const preparado = new URL(`rtk-${crypto.randomUUID()}.tmp`, recursos);
  try {
    if (destino === 'universal-apple-darwin') {
      const rutas = await Promise.all([
        descargar('aarch64-apple-darwin', temporal), descargar('x86_64-apple-darwin', temporal),
      ]);
      const lipo = Bun.spawn(['/usr/bin/lipo', '-create', ...rutas, '-output', Bun.fileURLToPath(preparado)]);
      if (await lipo.exited !== 0) throw new Error('No se pudo generar RTK universal');
    } else {
      await Bun.write(preparado, Bun.file(await descargar(destino as Destino, temporal)));
    }
    await chmod(preparado, 0o755);
    await rename(preparado, binario);
    console.log(`rtk-oss ${version} · ${destino}`);
  } finally {
    await rm(preparado, { force: true });
    await rm(temporal, { force: true, recursive: true });
  }
}
