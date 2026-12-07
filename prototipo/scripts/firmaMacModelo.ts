export function identidadQuimera(identidades: string): string | undefined {
  const huellas = new Set([...identidades.matchAll(/^[ \t]*\d+\)[ \t]+([0-9A-Fa-f]{40})[ \t]+"Quimera"[ \t]*$/gm)]
    .map((coincidencia) => coincidencia[1].toUpperCase()));
  if (huellas.size > 1) {
    throw new Error('Hay varias identidades Quimera. Indica la huella en APPLE_SIGNING_IDENTITY.');
  }
  return huellas.values().next().value;
}
