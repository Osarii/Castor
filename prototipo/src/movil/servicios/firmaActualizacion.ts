/** Firma Ed25519 del JSON canónico [version, archivo, notas, sha256]. Clave raw de 32 bytes en base64. */
export async function verificarFirmaActualizacion(
  manifiesto: { version: string; archivo: string; notas: string; sha256: string; firma: string },
  clavePublica: string,
): Promise<boolean> {
  try {
    const bytes = (base64: string) => Uint8Array.from(atob(base64), c => c.charCodeAt(0));
    const clave = await crypto.subtle.importKey('raw', bytes(clavePublica), 'Ed25519', false, ['verify']);
    return await crypto.subtle.verify('Ed25519', clave, bytes(manifiesto.firma),
      new TextEncoder().encode(JSON.stringify([manifiesto.version, manifiesto.archivo, manifiesto.notas, manifiesto.sha256])));
  } catch { return false; }
}
