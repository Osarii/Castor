// Exportación a CSV compatible con Excel en español (separador ";" y BOM UTF-8).
// columnas: [{ campo, titulo }]

function celda(valor) {
  if (valor === null || valor === undefined) return '';
  let texto = String(valor);
  if (typeof valor !== 'number' && /^[=+\-@\t\r]/.test(texto)) {
    texto = `'${texto}`;
  }
  return /[";\n\r]/.test(texto) ? `"${texto.replace(/"/g, '""')}"` : texto;
}

export function aCsv(filas, columnas) {
  const encabezado = columnas.map((c) => celda(c.titulo)).join(';');
  const cuerpo = filas.map((fila) => columnas.map((c) => celda(fila[c.campo])).join(';'));
  return `﻿${[encabezado, ...cuerpo].join('\r\n')}\r\n`;
}

export function enviarCsv(res, nombreArchivo, filas, columnas) {
  const seguro = nombreArchivo.replace(/[^a-zA-Z0-9_-]/g, '_');
  res.setHeader('Content-Type', 'text/csv; charset=utf-8');
  res.setHeader('Content-Disposition', `attachment; filename="${seguro}.csv"`);
  res.send(aCsv(filas, columnas));
}
