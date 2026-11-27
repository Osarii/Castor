export function direccionInternet(texto: string): string {
  const q = texto.trim();
  if (!q) throw new Error('Escribe una búsqueda o una dirección.');
  if (/^[a-z][a-z\d+.-]*:/i.test(q) && !/^https?:/i.test(q) && !/^[\w.-]+:\d+(?:[/?#]|$)/.test(q)) throw new Error('Solo se admiten direcciones HTTP y HTTPS.');
  if (/^https?:\/\//i.test(q) || (!/\s/.test(q) && /^(localhost|[\w-]+(?:\.[\w-]+)+)(:\d+)?([/?#]|$)/i.test(q))) {
    const local = /^(localhost|127\.0\.0\.1)(:\d+)?([/?#]|$)/i.test(q);
    const url = new URL(/^https?:/i.test(q) ? q : `${local ? 'http' : 'https'}://${q}`);
    if (url.username || url.password) throw new Error('Usa una dirección sin credenciales.');
    return url.href;
  }
  return `https://www.google.com/search?q=${encodeURIComponent(q)}`;
}
