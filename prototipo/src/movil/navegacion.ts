// Las vistas internas deben existir en history para que Atrás de Android
// vuelva dentro de la app en lugar de cerrar la WebView.
type Entrada = { ambito: string; ruta: string };

export function iniciarNavegacionMovil(
  ambito: string,
  inicial: string,
  aplicar: (ruta: string) => void,
) {
  let actual = inicial;
  const entrada = (ruta: string) => ({ quimeraMovil: { ambito, ruta } });
  const leer = (estado: unknown): Entrada | null => {
    if (!estado || typeof estado !== 'object' || !('quimeraMovil' in estado)) return null;
    const valor = estado.quimeraMovil;
    if (!valor || typeof valor !== 'object' || !('ambito' in valor) || !('ruta' in valor)) return null;
    return valor.ambito === ambito && typeof valor.ruta === 'string' ? valor as Entrada : null;
  };

  history.replaceState(entrada(inicial), '');
  history.pushState(entrada(inicial), '');

  const alVolver = (evento: PopStateEvent) => {
    const ruta = leer(evento.state)?.ruta ?? inicial;
    actual = ruta;
    aplicar(ruta);
    // Mantener una entrada detrás de Inicio evita que Atrás cierre la app.
    if (ruta === inicial) history.pushState(entrada(inicial), '');
  };
  window.addEventListener('popstate', alVolver);

  return {
    ir(ruta: string) {
      if (ruta === actual) return;
      actual = ruta;
      history.pushState(entrada(ruta), '');
      aplicar(ruta);
    },
    reemplazar(ruta: string) {
      actual = ruta;
      history.replaceState(entrada(ruta), '');
      aplicar(ruta);
    },
    volver() { history.back(); },
    destruir() { window.removeEventListener('popstate', alVolver); },
  };
}
