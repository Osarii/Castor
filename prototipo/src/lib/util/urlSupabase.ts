/** Rechaza credenciales y HTTP salvo loopback explícito en desarrollo. */
export function urlSupabaseValida(valor: string, desarrollo = false): URL | null {
  try {
    const url = new URL(valor);
    const loopback = ['localhost', '127.0.0.1', '[::1]'].includes(url.hostname);
    if (url.username || url.password || (url.protocol !== 'https:' && !(desarrollo && loopback && url.protocol === 'http:'))) return null;
    return url;
  } catch { return null; }
}
