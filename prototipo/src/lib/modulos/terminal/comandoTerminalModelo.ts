export function entradaComando(texto: string): string | undefined {
  if (/[\x00-\x1f\x7f-\x9f\u2028\u2029]/.test(texto)) return;
  const comando = texto.trim();
  if (comando && new TextEncoder().encode(comando).length < 8192) return comando + '\r';
}
