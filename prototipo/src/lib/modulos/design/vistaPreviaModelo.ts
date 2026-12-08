export const direccionPredeterminada = 'http://127.0.0.1:5173';

export function direccionProyecto(ejecucion: string, stack: readonly string[], comando = '') {
  for (const [, direccion] of ejecucion.matchAll(/(?:^|[\s(<`"'])(https?:\/\/[^\s<>`"')]+|(?:localhost|127\.0\.0\.1|\[::1\]):\d{1,5}(?:\/[^\s<>`"')]*)?)(?=[,.;]?(?:$|[\s<>`"')]))/gim)) {
    try {
      const texto = direccion.replace(/[.,;]+$/, '');
      const url = new URL(/^https?:\/\//i.test(texto) ? texto : `http://${texto}`);
      if (['127.0.0.1', 'localhost', '[::1]'].includes(url.hostname) && !url.username && !url.password) return url.href;
    } catch { /* El informe puede contener direcciones incompletas. */ }
  }
  const puerto = Number(/(?:^|\s)--port(?:=|\s+)(\d{1,5})(?=\s|$)/.exec(comando)?.[1]);
  if (puerto > 0 && puerto <= 65535) return `http://127.0.0.1:${puerto}`;
  return stack.some(tecnologia => /\b(?:next|nuxt)(?:\.js)?\b/i.test(tecnologia))
    ? 'http://127.0.0.1:3000'
    : direccionPredeterminada;
}

export function comandoProyecto(ejecucion: string, detectado: string): string {
  const arranque = /^(?:(?:npm|pnpm|yarn|bun) (?:run (?:dev|start|serve)|dev|start|serve)|(?:uv run )?(?:uvicorn|flask) [\w:./ -]+|(?:python3? |uv run )manage\.py runserver|deno task (?:dev|start)|cargo run|go run \.)$/i;
  for (const [, codigo, renglon] of ejecucion.matchAll(/`([^`\r\n]+)`|^([^`\r\n]+)$/gm)) {
    const candidato = (codigo ?? renglon).trim();
    const base = codigo ? candidato.split(/\s+--/, 1)[0] : candidato;
    if (arranque.test(base) && /^[\w@./:=,+ -]+$/.test(candidato)) return candidato;
  }
  return detectado.trim();
}

export function estadoVistaPrevia(abrio: boolean, tienePagina: boolean, conectando: boolean) {
  if (tienePagina) return 'lista';
  if (conectando) return 'conectando';
  return abrio ? 'sin-servidor' : 'sin-proyecto';
}

export function nombreArchivoCorto(ruta: string, limite = 24): string {
  const letras = [...ruta];
  if (letras.length <= limite) return ruta;
  return letras.slice(0, 5).join('') + '…' + letras.slice(-(limite - 6)).join('');
}
