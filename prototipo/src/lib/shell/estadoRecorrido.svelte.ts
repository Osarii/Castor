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
  { objetivo: 'riel', titulo: 'Lista de fuentes', texto: 'La lista de fuentes reúne Hoy, Conversar, Proyectos y los agentes registrados.' },
  { objetivo: 'arbol', titulo: 'Proyectos y tareas', texto: 'Abre Todos los proyectos para ver la lista. Puedes elegir Lienzo, Fases o Integración de fases desde la barra superior.' },
  { objetivo: 'bandeja', titulo: 'Hoy', texto: 'Abre cada sección para ver qué te necesita, qué está en curso o qué terminó hoy. Recorre las filas con J y K y abre una con Intro.', tecla: 'J K ↩' },
  { objetivo: 'necesitan', titulo: 'Lo que te necesita', texto: 'Este contador te dice cuántas tareas esperan tu decisión. Con ⌘↩ saltas a la siguiente sin buscarla.', tecla: '⌘↩' },
  { objetivo: 'buscar', titulo: 'Buscar o ejecutar', texto: 'Escribe parte del nombre de una tarea, de un proyecto o de un comando: nueva tarea, cambiar de sección, cambiar el tema…', tecla: '⌘K' },
  { titulo: 'Dentro de una tarea', texto: 'Dentro de una tarea puedes abrir Chat, Fases, Cambios y Diseño desde sus pestañas.' },
  { titulo: 'Nada gasta cuota sin tu permiso', texto: 'Quimera propone las fases de cada tarea, pero ningún agente arranca hasta que pulsas «Continuar». Antes de hacerlo puedes revisar los cambios y pedir ajustes en el chat.' },
  { objetivo: 'trabajando', titulo: 'Agentes trabajando', texto: 'La barra de estado muestra agentes en actividad y consumo. Abre herramientas desde el menú Ventana o con ⌘K.' },
];

export const recorrido = $state({ activo: false, paso: 0 });

export function recorridoPendiente(): boolean {
  try { return localStorage.getItem(CLAVE) !== VERSION_RECORRIDO; } catch { return false; }
}

export function iniciarRecorrido() { irSeccion('hoy'); recorrido.paso = 0; recorrido.activo = true; }

export function terminarRecorrido() {
  recorrido.activo = false;
  try { localStorage.setItem(CLAVE, VERSION_RECORRIDO); } catch { /* sin almacenamiento: se volverá a ofrecer */ }
}
