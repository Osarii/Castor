export type ModoPermisos = 'completo' | 'medio' | 'estricto';
export const NOMBRES: Record<ModoPermisos, string> = { completo: 'Completo', medio: 'Medio', estricto: 'Estricto' };
export const DESCRIPCIONES: Record<ModoPermisos, string> = {
  completo: 'Todo el proyecto, sin aprobación por fase. Hasta 10 reparaciones y 96 llamadas por intento.',
  medio: 'Todo el proyecto, una aprobación al iniciar la tarea. Hasta 3 reparaciones y 32 llamadas por intento.',
  estricto: 'Solo archivos exactos autorizados, aprobación por fase. Sin reparaciones y 3 llamadas por intento.',
};
export const CONFIRMACION_COMPLETO = 'La IA podrá crear y modificar archivos en todo el proyecto y avanzar sin pedirte aprobación por fase. Mantiene un tope total de uso. Secretos, llaves, Git y rutas externas deben seguir protegidos; publicar o hacer push requiere permiso explícito. El motor actual todavía no puede garantizar todo esto y bloqueará la ejecución. ¿Elegir Completo?';
export const LIMITACION_MOTOR = 'Ejecución bloqueada: el motor actual no garantiza proteger secretos y evitar publicaciones en todos los proveedores. Internet, instalar dependencias y comandos generales necesitan un canal controlado pendiente de implementar. Elegir un modo guarda la política, pero no inicia agentes.';
export function normalizarModo(valor: unknown): ModoPermisos {
  return valor === 'completo' || valor === 'estricto' ? valor : 'medio';
}
export function nombreGuardado(valor: unknown): string {
  return valor == null ? 'Heredado · conserva su política' : NOMBRES[normalizarModo(valor)];
}
