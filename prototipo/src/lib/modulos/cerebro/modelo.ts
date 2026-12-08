export const tipos = ['avance', 'comentario', 'pregunta', 'leccion', 'decision'] as const;
export const etiquetas: Record<string, string> = { avance: 'Avance', comentario: 'Comentario', pregunta: 'Pregunta', leccion: 'Lección', decision: 'Decisión' };
export interface Nota { id: string; tipo: string; texto: string; archivos: string[]; tarea: string; caduca?: number }
export interface Memoria { version: number; activo: boolean; notas: Nota[] }
export function repositorioProyecto(proyecto: { repo?: string } | undefined, repoChat?: string): string {
  return proyecto ? proyecto.repo || repoChat || '' : '';
}
export function filtrar(notas: Nota[], tipo: string, texto: string, ahora = Date.now() / 1000): Nota[] {
  const busqueda = texto.trim().toLocaleLowerCase('es');
  return notas.filter(n => (n.caduca === undefined || n.caduca > ahora) && (!tipo || n.tipo === tipo) && `${n.texto} ${n.tarea} ${n.archivos.join(' ')}`.toLocaleLowerCase('es').includes(busqueda)).reverse();
}
export function caducidad(segundos: number): string {
  return new Date(segundos * 1000).toLocaleDateString('es-CR', { day: 'numeric', month: 'short', year: 'numeric' });
}
