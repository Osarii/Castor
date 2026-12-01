export const tipos = ['avance', 'comentario', 'pregunta', 'leccion', 'decision'] as const;
export const etiquetas: Record<string, string> = { avance: 'Avance', comentario: 'Comentario', pregunta: 'Pregunta', leccion: 'Lección', decision: 'Decisión' };
export interface Nota { id: string; tipo: string; texto: string; archivos: string[]; tarea: string }
export interface Memoria { version: number; activo: boolean; notas: Nota[] }
export function filtrar(notas: Nota[], tipo: string, texto: string): Nota[] {
  const busqueda = texto.trim().toLocaleLowerCase('es');
  return notas.filter(n => (!tipo || n.tipo === tipo) && `${n.texto} ${n.tarea} ${n.archivos.join(' ')}`.toLocaleLowerCase('es').includes(busqueda)).reverse();
}
