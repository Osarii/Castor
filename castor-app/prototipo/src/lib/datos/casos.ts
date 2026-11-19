// Datos de EJEMPLO para el prototipo. En la app real los entrega la capa de servicios (Tauri).
import type { Caso } from '$lib/tipos';

export const casos: Caso[] = [
  { k: 'inventario excel stock ferreteria sucursal proveedor', sim: 0.78, titulo: 'Inventario en Excel desincronizado entre sucursales', meta: 'Ferretería · Heredia · 3 semanas' },
  { k: 'pedidos whatsapp pago confirmacion panaderia', sim: 0.71, titulo: 'Pedidos por WhatsApp sin confirmación de pago', meta: 'Panadería · Cartago · 2 semanas' },
  { k: 'citas recordatorio agenda duplicados clinica', sim: 0.66, titulo: 'Recordatorios de citas que llegan duplicados', meta: 'Consultorio · San José · 1 semana' },
];
