// Ejecutar en el flujo protegido, después de firmar el APK. La clave privada PEM queda fuera del repositorio.
import { createHash, createPrivateKey, sign } from 'node:crypto';

const rutaClave = process.env.QUIMERA_MANIFIESTO_CLAVE_PRIVADA;
if (!rutaClave) throw new Error('Falta QUIMERA_MANIFIESTO_CLAVE_PRIVADA (ruta a clave Ed25519 PEM).');
const clave = createPrivateKey(await Bun.file(rutaClave).text());
if (clave.asymmetricKeyType !== 'ed25519') throw new Error('La clave debe ser Ed25519.');
const ruta = new URL('./gen/publicar/movil.json', import.meta.url);
const manifiesto = await Bun.file(ruta).json();
if (!/^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$/.test(manifiesto.version)
  || manifiesto.archivo !== `quimera-${manifiesto.version}.apk` || typeof manifiesto.notas !== 'string') {
  throw new Error('Manifiesto inválido');
}
const apk = Bun.file(new URL(`./gen/publicar/${manifiesto.archivo}`, import.meta.url));
const hash = createHash('sha256');
for await (const bloque of apk.stream()) hash.update(bloque);
manifiesto.sha256 = hash.digest('hex');
manifiesto.firma = sign(null, Buffer.from(JSON.stringify([
  manifiesto.version, manifiesto.archivo, manifiesto.notas, manifiesto.sha256,
])), clave).toString('base64');
await Bun.write(ruta, `${JSON.stringify(manifiesto, null, 2)}\n`);
