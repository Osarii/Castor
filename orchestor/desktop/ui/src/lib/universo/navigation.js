export const inicio = () => ({ galaxia: null, run: null, agente: null });
export function navegar(actual, nivel, id = null) {
  if (nivel === 'universo') return inicio();
  if (nivel === 'galaxia') return { galaxia: id, run: null, agente: null };
  if (nivel === 'sistema' && actual.galaxia) return { ...actual, run: id, agente: null };
  if (nivel === 'agente' && actual.run) return { ...actual, agente: id };
  return actual;
}
export const nivelActual = n => n.agente ? 'agente' : n.run ? 'sistema' : n.galaxia ? 'galaxia' : 'universo';
