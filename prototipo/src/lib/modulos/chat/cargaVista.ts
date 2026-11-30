/** Acota la espera del módulo local; no consulta al orquestador ni inicia agentes. */
export async function cargarVistaChat(
  importar = () => import('./VistaChat.svelte'),
  plazo = 15_000,
) {
  let reloj: ReturnType<typeof setTimeout> | undefined;
  try {
    return await Promise.race([
      importar(),
      new Promise<never>((_, reject) => {
        reloj = setTimeout(() => reject(new Error('El chat tardó demasiado en abrirse.')), plazo);
      }),
    ]);
  } finally {
    clearTimeout(reloj);
  }
}
