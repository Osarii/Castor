// Datos de EJEMPLO para el prototipo. En la app real los entrega la capa de servicios (Tauri).
import type { Dispositivo } from '$lib/tipos';

export const dispositivos: Dispositivo[] = [
  { id: 'mac', nombre: 'Esta Mac', sistema: 'mac', detalle: 'macOS · donde estás ahora', enLinea: true, actual: true },
  { id: 'pc', nombre: 'PC Windows', sistema: 'windows', detalle: 'Bot de reuniones y buscador', enLinea: true },
];
