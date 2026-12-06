export type UsoLocal = { ultimasCincoHoras: number; ultimosSieteDias: number };

export function tokensLocales(uso: UsoLocal | null | undefined, minutos: number): number | null {
  const valor = minutos === 300 ? uso?.ultimasCincoHoras : minutos === 10080 ? uso?.ultimosSieteDias : undefined;
  return typeof valor === 'number' && Number.isSafeInteger(valor) && valor >= 0 ? valor : null;
}
