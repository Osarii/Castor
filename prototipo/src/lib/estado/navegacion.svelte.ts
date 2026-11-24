// Navegación: qué pantalla se ve, si DEVSEC está abierto y qué proyecto está desplegado.
// Vive mientras la ventana está abierta: nada se recarga al cambiar de sección.

export type Pantalla = 'design' | 'lienzo' | 'chat' | 'panel' | 'reuniones' | 'transcripciones' | 'castor' | 'trabajos' | 'escucha';

export const nav = $state({
  pantalla: 'lienzo' as Pantalla,
  devsec: false,
  abierto: null as string | null,
  menuMovil: false,
  proyectosMinimizados: false,
});

export function alternarMenuMovil() {
  nav.menuMovil = !nav.menuMovil;
}

export function cerrarMenuMovil() {
  nav.menuMovil = false;
}

export function ir(pantalla: Pantalla, proyecto?: string) {
  pedidoPantalla++; // anula un cambio diferido pendiente
  nav.pantalla = pantalla;
  nav.menuMovil = false;
  if (pantalla === 'lienzo' && proyecto) nav.abierto = proyecto;
}

let pedidoPantalla = 0;
/** Cambia de pantalla DOS cuadros después: así el deslizamiento de la barra
 *  arranca en el acto y el trabajo de la pantalla nueva no lo retrasa. */
function cambiarLuego(destino: Pantalla) {
  const mio = ++pedidoPantalla;
  requestAnimationFrame(() => requestAnimationFrame(() => {
    if (mio === pedidoPantalla) nav.pantalla = destino;
  }));
}

export function abrirDevsec(abrir: boolean) {
  nav.devsec = abrir;
  if (abrir && (nav.pantalla === 'lienzo' || nav.pantalla === 'chat')) cambiarLuego('panel');
  if (!abrir && nav.pantalla !== 'lienzo' && nav.pantalla !== 'chat') cambiarLuego('lienzo');
}

/** Abre el chat de orquestación de un proyecto en el área principal. */
export function abrirChat() {
  pedidoPantalla++;
  nav.devsec = false;
  nav.pantalla = 'chat';
  nav.menuMovil = false;
}

/** Abre el módulo «Escucha» (reportar bugs) desde cualquier pantalla, con la barra de DEVSEC visible. */
export function abrirReportarBugs() {
  nav.devsec = true;
  ir('escucha');
}

export function alternarProyecto(id: string) {
  nav.abierto = nav.abierto === id ? null : id;
}

export function cerrarProyecto() {
  nav.abierto = null;
}

export function abrirEnLienzo(id: string) {
  pedidoPantalla++;
  nav.devsec = false;
  nav.pantalla = 'lienzo';
  nav.abierto = id;
}

/** Escape: primero pliega el proyecto; si no hay, sale de DEVSEC. */
export function retroceder() {
  if (nav.menuMovil) nav.menuMovil = false;
  else if (nav.pantalla === 'lienzo' && nav.abierto) nav.abierto = null;
  else if (nav.devsec) abrirDevsec(false);
}
