/** Una sola URL permite reutilizar la imagen estática al pausarla o previsualizarla. */
export function crearUrlsFondo(imagen: Blob, fija: Blob) {
  const url = URL.createObjectURL(imagen);
  return { url, quieto: fija === imagen ? url : URL.createObjectURL(fija) };
}

export function liberarUrlsFondo(url: string, quieto: string) {
  for (const valor of new Set([url, quieto])) if (valor) URL.revokeObjectURL(valor);
}
