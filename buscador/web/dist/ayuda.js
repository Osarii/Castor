/**
 * Inicializador ligero para `ayuda.html`.
 * Permite aplicar tema claro/oscuro o vista móvil por parámetro de consulta (`?theme=dark`, `?viewport=360`).
 */

if (typeof window !== 'undefined' && typeof document !== 'undefined') {
  const params = new URLSearchParams(window.location.search);
  const forcedTheme = params.get('theme');
  if (forcedTheme === 'light' || forcedTheme === 'dark') {
    document.documentElement.setAttribute('data-theme', forcedTheme);
  }
  if (params.get('viewport') === '360') {
    document.documentElement.setAttribute('data-viewport', '360');
  }
}

