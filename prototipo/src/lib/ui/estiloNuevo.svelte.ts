const CLAVE = 'quimera:estilo-ui-nuevo-v1';
export const estiloUiNuevo = $state({ activo: false, cargado: false });

export function iniciarEstiloUiNuevo() {
  if (estiloUiNuevo.cargado || typeof localStorage === 'undefined') return;
  estiloUiNuevo.activo = localStorage.getItem(CLAVE) === '1';
  estiloUiNuevo.cargado = true;
}

export function fijarEstiloUiNuevo(activo: boolean) {
  estiloUiNuevo.activo = activo;
  try { localStorage.setItem(CLAVE, activo ? '1' : '0'); } catch { /* La preferencia se conserva durante esta sesión. */ }
}
