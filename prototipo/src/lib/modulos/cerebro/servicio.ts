import { cerebro } from '$lib/servicios/cerebro';
import type { Memoria } from './modelo';
import type { Pregunta } from './preguntas';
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
