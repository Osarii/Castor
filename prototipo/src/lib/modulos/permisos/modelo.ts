export type ModoPermisos = 'completo' | 'medio' | 'estricto';
export const NOMBRES: Record<ModoPermisos, string> = { completo: 'Completo', medio: 'Medio', estricto: 'Estricto' };
export const DESCRIPCIONES: Record<ModoPermisos, string> = {
  completo: 'Escritura dentro del proyecto según el alcance del plan. Hasta 10 reparaciones y 96 llamadas por intento.',
  medio: 'Escritura dentro del proyecto según el alcance del plan. Hasta 3 reparaciones y 32 llamadas por intento.',
  estricto: 'Escritura solo en archivos exactos autorizados. Hasta 3 llamadas por intento y 0 reparaciones.',
};
export const CONFIRMACION_COMPLETO = 'Al aceptar el plan, la IA ejecutará e integrará las fases automáticamente dentro del alcance autorizado. Completo permite hasta 10 reparaciones y 96 llamadas por intento, con un tope total de uso. En Claude para macOS con sesión por archivo o token propio se bloquean datos privados mediante una lista de mejor esfuerzo. No es infalible. ¿Elegir Completo?';
export const LIMITACION_MOTOR = 'Completo y Medio con Claude en macOS (sesión por archivo o token propio): internet, comandos y dependencias; bloqueo de secretos, llaves, llavero, correo, navegadores, otras sesiones y datos ajenos al proyecto. Escritura solo en el proyecto, los datos de sesión y un temporal privado; no puede cambiar ajustes, hooks ni extensiones de su carpeta de sesión. El llavero de macOS siempre queda bloqueado para Claude. Las pruebas y la preparación no tienen acceso a las carpetas de sesión. El bloqueo no es infalible: la sesión propia es accesible para Claude, puede haber secretos en lugares no previstos y con internet puede enviar lo que logre leer. Sin secretos de entorno ni agente SSH heredados bajo el bloqueo privado. Codex mantiene su sandbox nativo sin ampliar red; Antigravity y otras plataformas mantienen las restricciones anteriores, sin este bloqueo privado. Estricto y las tareas heredadas conservan sus reglas.';
export function normalizarModo(valor: unknown): ModoPermisos {
  return valor === 'completo' || valor === 'estricto' ? valor : 'medio';
}
export function nombreGuardado(valor: unknown): string {
  return valor == null ? 'Heredado · conserva su política' : NOMBRES[normalizarModo(valor)];
}
