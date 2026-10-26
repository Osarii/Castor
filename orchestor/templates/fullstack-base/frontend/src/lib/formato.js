const formatoMoneda = new Intl.NumberFormat('es-CR', { style: 'currency', currency: 'CRC' });
const formatoNumero = new Intl.NumberFormat('es-CR');

export function formatearMoneda(n) {
  return formatoMoneda.format(n);
}

export function formatearNumero(n) {
  return formatoNumero.format(n);
}
