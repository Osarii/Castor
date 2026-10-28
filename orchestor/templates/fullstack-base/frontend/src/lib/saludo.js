// Saludo según la hora local: «Buenos días», «Buenas tardes» o «Buenas noches».
export function saludoSegunHora(fecha = new Date()) {
  const hora = fecha.getHours();
  if (hora >= 5 && hora < 12) return 'Buenos días';
  if (hora >= 12 && hora < 19) return 'Buenas tardes';
  return 'Buenas noches';
}

// Fecha corta en español de Costa Rica: «mar 27 oct».
export function fechaCorta(fecha = new Date()) {
  return new Intl.DateTimeFormat('es-CR', { weekday: 'short', day: 'numeric', month: 'short' })
    .format(fecha)
    .replace(/\./g, '')
    .replace(/^./, (letra) => letra.toUpperCase());
}
