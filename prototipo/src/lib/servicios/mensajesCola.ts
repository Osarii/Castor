export function notaValida(texto: string): boolean {
  const nota = texto.trim();
  return nota.length > 0 && [...nota].length <= 1000 && !nota.includes('\0');
}
