// Datos de EJEMPLO para el prototipo. En la app real los entrega la capa de servicios (Tauri).
import type { Reunion } from '$lib/tipos';

export const reuniones: Reunion[] = [
  { cuando: 'HOY · EN 25 MIN', hora: '10:30', cliente: 'Ferretería El Roble', detalle: 'Revisión de requisitos · don Luis, Ana', ahora: true },
  { cuando: 'HOY', hora: '15:30', cliente: 'Clínica Dental Sonrisa', detalle: 'Primera entrevista · Dra. Vargas' },
  { cuando: 'HOY', hora: '17:00', cliente: 'Panadería La Espiga', detalle: 'Seguimiento del piloto · doña Marta' },
  { cuando: 'JUEVES 19', hora: '10:00', cliente: 'Taller Herrera', detalle: 'Primera entrevista · Esteban Herrera' },
];
