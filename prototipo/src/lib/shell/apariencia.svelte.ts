const CLAVE = 'castor-menu-compacto';
function compactoGuardado() {
  try { return localStorage.getItem(CLAVE) !== '0'; } catch { return true; }
}

export const apariencia = $state({ menuCompacto: compactoGuardado() });

export function alternarMenuCompacto() {
  apariencia.menuCompacto = !apariencia.menuCompacto;
  try { localStorage.setItem(CLAVE, apariencia.menuCompacto ? '1' : '0'); } catch {}
}
