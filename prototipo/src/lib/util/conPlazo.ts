/** Limita la espera sin cancelar la operación; su dueño debe liberar resultados tardíos. */
export async function conPlazo<T>(operacion: Promise<T>, mensaje: string, plazo = 15_000): Promise<T> {
  let reloj: ReturnType<typeof setTimeout> | undefined;
  try {
    return await Promise.race([
      operacion,
      new Promise<never>((_, reject) => { reloj = setTimeout(() => reject(new Error(mensaje)), plazo); }),
    ]);
  } finally { clearTimeout(reloj); }
}
