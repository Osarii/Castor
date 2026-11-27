// Recorrido guiado de la ventana principal. Se muestra una vez por versión y se puede repetir desde ⌘K.

import { irSeccion } from '$lib/estado';

export const VERSION_RECORRIDO = '0.1.6';
const CLAVE = 'castor:recorrido-visto';

export type PasoRecorrido = {
  /** Valor de data-recorrido del elemento a iluminar; sin objetivo, la tarjeta va al centro. */
  objetivo?: string;
  titulo: string;
  texto: string;
  tecla?: string;
};

export const pasosRecorrido: PasoRecorrido[] = [
  { titulo: 'Bienvenido a Quimera', texto: 'Quimera organiza el trabajo de los agentes de IA por proyecto y por tarea. Te mostramos cada parte de la ventana en menos de un minuto.' },
  { objetivo: 'riel', titulo: 'Secciones', texto: 'Trabajo es donde vives el día a día. Reuniones guarda las llamadas transcritas, Reportes recibe lo que llega del portal público y Biblioteca guarda casos anteriores.' },
  { objetivo: 'arbol', titulo: 'Proyectos y tareas', texto: 'Cada proyecto es un repositorio. Dentro van sus tareas, con un ícono que dice su estado. Usa + para crear un proyecto o una tarea.' },
  { objetivo: 'bandeja', titulo: 'Bandeja de trabajo', texto: 'Todas tus tareas agrupadas por lo que necesitan de ti: primero las que esperan tu decisión, luego las que avanzan solas y las terminadas que aún no revisas. Recórrela con J y K, y abre con Enter.', tecla: 'J K ↩' },
  { objetivo: 'necesitan', titulo: 'Lo que te necesita', texto: 'Este contador te dice cuántas tareas esperan tu decisión. Con ⌘⇧J saltas a la siguiente sin buscarla.', tecla: '⌘⇧J' },
  { objetivo: 'buscar', titulo: 'Buscar o ejecutar', texto: 'Escribe parte del nombre de una tarea, de un proyecto o de un comando: nueva tarea, cambiar de sección, cambiar el tema…', tecla: '⌘K' },
  { objetivo: 'pestanas', titulo: 'Tareas abiertas', texto: 'Cada tarea que abres queda como pestaña. Dentro de una tarea tienes Chat, Fases, Cambios y Diseño, y cambias entre ellas con ⌘1 a ⌘4.', tecla: '⌘1–4' },
  { titulo: 'Nada gasta cuota sin tu permiso', texto: 'Quimera propone las fases de cada tarea, pero ningún agente arranca hasta que pulsas «Continuar». Antes de hacerlo puedes revisar los cambios y pedir ajustes en el chat.' },
  { objetivo: 'trabajando', titulo: 'Agentes trabajando', texto: 'Arriba ves cuántos agentes trabajan. Desde esta barra puedes añadir paneles y recuperar ventanas. El tema se cambia desde la barra inferior. Puedes repetir este recorrido desde ⌘K.' },
];

export const recorrido = $state({ activo: false, paso: 0 });

export function recorridoPendiente(): boolean {
  try { return localStorage.getItem(CLAVE) !== VERSION_RECORRIDO; } catch { return false; }
}

export function iniciarRecorrido() { irSeccion('proyectos'); recorrido.paso = 0; recorrido.activo = true; }

export function terminarRecorrido() {
  recorrido.activo = false;
  try { localStorage.setItem(CLAVE, VERSION_RECORRIDO); } catch { /* sin almacenamiento: se volverá a ofrecer */ }
}
