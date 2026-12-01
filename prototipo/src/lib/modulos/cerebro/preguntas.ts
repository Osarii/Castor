export interface Pregunta {
  objetivo: string;
  titulo: string;
  tarea: string;
  mision: string;
  pregunta: string;
}

export function errorRespuesta(texto: string): string {
  const respuesta = texto.trim();
  return !respuesta || [...respuesta].length > 900 || respuesta.includes('\0')
    ? 'Escribe una respuesta de 1 a 900 caracteres, sin caracteres NUL.' : '';
}
