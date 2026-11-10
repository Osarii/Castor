export function nombreCorto(texto, respaldo = 'Sin nombre') {
  const limpio = (texto ?? '').trim().replace(/\s+/g, ' ');
  if (!limpio || /^[0-9a-f]{8}-[0-9a-f-]{27,}$/i.test(limpio)) return respaldo;
  const frase = limpio.split(/[.!?\n]/, 1)[0].trim();
  const titulo = frase.replace(/^(quiero que|necesito que|por favor|implementa|crea|haz|hacer)\s+/i, '').split(/[,;:]/, 1)[0].trim();
  return titulo.length > 48 ? `${titulo.slice(0, 45).trimEnd()}…` : titulo || respaldo;
}
