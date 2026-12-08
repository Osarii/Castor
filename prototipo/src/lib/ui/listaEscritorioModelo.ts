export function siguienteFila(tecla: string, indice: number, total: number, horizontal = false) {
  if (indice < 0 || total < 1) return null;
  if (horizontal && tecla === 'ArrowRight') tecla = 'ArrowDown';
  if (horizontal && tecla === 'ArrowLeft') tecla = 'ArrowUp';
  switch (tecla) {
    case 'Home': return 0;
    case 'End': return total - 1;
    case 'ArrowDown': case 'j': return Math.min(total - 1, indice + 1);
    case 'ArrowUp': case 'k': return Math.max(0, indice - 1);
    default: return null;
  }
}
