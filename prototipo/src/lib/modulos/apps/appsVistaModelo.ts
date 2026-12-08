const marcaApp = 'Construir la app de escritorio «';

export function pedidoAppEscritorio(nombre: string, descripcion: string) {
  return `${marcaApp}${nombre.trim()}».

${descripcion.trim()}`;
}

export function esPedidoAppEscritorio(criterio: string) {
  return criterio.startsWith(marcaApp);
}
