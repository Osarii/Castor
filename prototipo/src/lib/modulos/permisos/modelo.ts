export type ModoPermisos = 'completo' | 'medio' | 'estricto';
export const NOMBRES: Record<ModoPermisos, string> = { completo: 'Completo', medio: 'Medio', estricto: 'Estricto' };
export const DESCRIPCIONES: Record<ModoPermisos, string> = {
  completo: 'Todo el proyecto, sin aprobación por fase. Hasta 10 reparaciones y 96 llamadas por intento.',
  medio: 'Todo el proyecto, una aprobación al iniciar la tarea. Hasta 3 reparaciones y 32 llamadas por intento.',
  estricto: 'Solo archivos exactos autorizados, aprobación por fase. Sin reparaciones y 3 llamadas por intento.',
};
export const CONFIRMACION_COMPLETO = 'La IA podrá trabajar en todo el proyecto sin aprobación por fase, con un tope total de uso. En Claude para macOS con sesión por archivo se bloquean datos privados mediante una lista de mejor esfuerzo. No es infalible. Con sesión en el llavero, Claude trabaja con las reglas de siempre y sin el bloqueo privado. ¿Elegir Completo?';
export const LIMITACION_MOTOR = 'Completo y Medio con Claude en macOS y sesión por archivo: internet, comandos y dependencias; bloqueo de secretos, llaves, llavero, correo, navegadores, otras sesiones y datos ajenos al proyecto. Escritura solo en el proyecto, los datos de sesión y un temporal privado; no puede cambiar ajustes, hooks ni extensiones de su carpeta de sesión. Con sesión en el llavero, Claude trabaja con las reglas de siempre y sin el bloqueo privado; conserva el ajuste de acceso al llavero. Las pruebas y la preparación no tienen acceso a las carpetas de sesión. El bloqueo no es infalible: la sesión propia es accesible para Claude, puede haber secretos en lugares no previstos y con internet puede enviar lo que logre leer. Sin secretos de entorno ni agente SSH heredados bajo el bloqueo privado. Codex mantiene su sandbox nativo sin ampliar red; Antigravity y otras plataformas mantienen las restricciones anteriores, sin este bloqueo privado. Estricto y las tareas heredadas conservan sus reglas.';
export function normalizarModo(valor: unknown): ModoPermisos {
  return valor === 'completo' || valor === 'estricto' ? valor : 'medio';
}
export function nombreGuardado(valor: unknown): string {
  return valor == null ? 'Heredado · conserva su política' : NOMBRES[normalizarModo(valor)];
}
