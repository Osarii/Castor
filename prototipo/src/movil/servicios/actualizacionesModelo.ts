export type Manifiesto = { version: string; archivo: string; notas: string; sha256: string; firma: string };

const VERSION = /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-((?:0|[1-9]\d*|[0-9A-Za-z-]*[A-Za-z-][0-9A-Za-z-]*)(?:\.(?:0|[1-9]\d*|[0-9A-Za-z-]*[A-Za-z-][0-9A-Za-z-]*))*))?(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?$/;

export function compararVersiones(a: string, b: string): number {
  if (!VERSION.test(a) || !VERSION.test(b)) throw new Error('Versión inválida');
  const [, mayorA, menorA, parcheA, previoA] = VERSION.exec(a)!;
  const [, mayorB, menorB, parcheB, previoB] = VERSION.exec(b)!;
  const partesA = [mayorA, menorA, parcheA], partesB = [mayorB, menorB, parcheB];
  for (let i = 0; i < 3; i++) {
    const diferencia = BigInt(partesA[i]) - BigInt(partesB[i]);
    if (diferencia) return diferencia > 0n ? 1 : -1;
  }
  if (!previoA || !previoB) return previoA ? -1 : previoB ? 1 : 0;
  const previosA = previoA.split('.'), previosB = previoB.split('.');
  for (let i = 0; i < Math.max(previosA.length, previosB.length); i++) {
    if (previosA[i] === undefined || previosB[i] === undefined) return previosA[i] === undefined ? -1 : 1;
    if (previosA[i] === previosB[i]) continue;
    const numericoA = /^\d+$/.test(previosA[i]), numericoB = /^\d+$/.test(previosB[i]);
    if (numericoA && numericoB) return BigInt(previosA[i]) > BigInt(previosB[i]) ? 1 : -1;
    if (numericoA !== numericoB) return numericoA ? -1 : 1;
    return previosA[i] > previosB[i] ? 1 : -1;
  }
  return 0;
}

export function validarManifiesto(valor: unknown): Manifiesto | null {
  if (!valor || typeof valor !== 'object') return null;
  const { version, archivo, notas, sha256, firma } = valor as Record<string, unknown>;
  if (typeof version !== 'string' || !VERSION.test(version)
    || typeof archivo !== 'string' || archivo !== `quimera-${version}.apk`
    || typeof notas !== 'string' || typeof sha256 !== 'string' || !/^[0-9a-f]{64}$/.test(sha256)
    || typeof firma !== 'string') return null;
  return { version, archivo, notas, sha256, firma };
}

