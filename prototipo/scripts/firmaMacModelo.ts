function huellas(identidades: string, nombre: string): Set<string> {
  const linea = new RegExp(`^[ \\t]*\\d+\\)[ \\t]+([0-9A-Fa-f]{40})[ \\t]+"${nombre}"[ \\t]*$`, 'gm');
  return new Set([...identidades.matchAll(linea)].map((coincidencia) => coincidencia[1].toUpperCase()));
}

/** Prefiere la identidad «Quimera»; si no existe, usa el certificado de desarrollo de Apple. */
export function identidadQuimera(identidades: string): string | undefined {
  for (const [nombre, etiqueta] of [['Quimera', 'Quimera'], ['Apple Development: [^"\\n]+', 'Apple Development']]) {
    const encontradas = huellas(identidades, nombre);
    if (encontradas.size > 1) {
      throw new Error(`Hay varias identidades ${etiqueta}. Indica la huella en APPLE_SIGNING_IDENTITY.`);
    }
    if (encontradas.size) return encontradas.values().next().value;
  }
  return undefined;
}

/** Identidad para firmar en esta Mac, o `undefined` si la compilación queda con la firma habitual. */
export function identidadLocal(env: Record<string, string | undefined>): string | undefined {
  if (process.platform !== 'darwin' || env.APPLE_CERTIFICATE) return undefined;
  if (env.APPLE_SIGNING_IDENTITY) return env.APPLE_SIGNING_IDENTITY;
  const resultado = Bun.spawnSync(['/usr/bin/security', 'find-identity', '-v', '-p', 'codesigning']);
  return resultado.success ? identidadQuimera(resultado.stdout.toString()) : undefined;
}

/** Variable con la que Cargo ejecuta el binario a través del firmador. */
export function variableRunner(arquitectura: string): string {
  return `CARGO_TARGET_${arquitectura === 'arm64' ? 'AARCH64' : 'X86_64'}_APPLE_DARWIN_RUNNER`;
}
