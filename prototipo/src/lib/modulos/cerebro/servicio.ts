import { cerebro } from '$lib/servicios/cerebro';
import type { Memoria } from './modelo';
import type { Pregunta } from './preguntas';
import type { Directorio } from './directorio';
export function estadoDirectorio(repo: string) { return cerebro<Directorio>('directorio_estado', { repo }); }
export function calcularDirectorio(repo: string) { return cerebro<Directorio>('directorio_calcular', { repo }); }
export function desactivarDirectorio(repo: string) { return cerebro<Directorio>('directorio_desactivar', { repo }); }
export function cargar(repo: string) { return cerebro<Memoria>('listar', { repo }); }
export function activar(repo: string, activo: boolean) { return cerebro<Memoria>('activar', { repo, activo }); }
export function borrar(repo: string, id: string) { return cerebro<Memoria>('borrar', { repo, id }); }
export function preguntas(repo: string) { return cerebro<Pregunta[]>('preguntas', { repo }); }
export function responder(repo: string, p: Pregunta, respuesta: string) {
  return cerebro<null>('responder', { repo, objetivo: p.objetivo, tarea: p.tarea, mision: p.mision, respuesta });
}
export function cancelarPregunta(repo: string, p: Pregunta) {
  return cerebro<null>('cancelar_pregunta', { repo, objetivo: p.objetivo, tarea: p.tarea, mision: p.mision });
}
