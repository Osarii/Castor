// Datos de EJEMPLO para el prototipo. En la app real los entrega la capa de servicios (Tauri).
import type { Turno } from '$lib/tipos';

export const transcripcion: Turno[] = [
  { quien: 'fde', t: '03:05', texto: '¿Cómo llevan hoy el inventario de tornillería?' },
  { quien: 'emp', t: '03:12', texto: 'Todo está en un Excel que actualiza don Luis cada viernes.', choque: true },
  { quien: 'fde', t: '05:02', texto: '¿Y los pedidos a proveedores, cuándo se hacen?' },
  { quien: 'emp', t: '05:10', texto: 'Los martes, después de revisar el Excel. Si falta algo urgente, Ana llama directo.' },
  { quien: 'emp', t: '09:55', texto: 'Somos tres los que tocamos ese archivo. A veces se pisan los cambios.' },
  { quien: 'emp', t: '14:40', texto: 'El Excel lo actualizamos los miércoles, así ya sabemos qué pedir.', choque: true },
  { quien: 'fde', t: '14:52', texto: 'Perfecto. Lo anoto para confirmarlo en la próxima reunión.' },
];
