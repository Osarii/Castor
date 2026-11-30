/** Una operación nativa a la vez; la geometría pendiente siempre es la más reciente. */
export function crearCiclo<T>(transmitir: (accion: string, datos: Record<string, unknown>) => Promise<T>) {
  let cola = Promise.resolve();
  let cerrada = false;
  let area: Record<string, unknown> = {};
  let pendiente: Promise<void> | undefined;
  function enviar(accion: string, datos: Record<string, unknown> = {}): Promise<T> {
    const resultado = cola.then(() => {
      if (cerrada && accion !== 'close') throw new Error('Navegador cerrado');
      return transmitir(accion, datos);
    });
    cola = resultado.then(() => {}, () => {});
    return resultado;
  }
  return {
    enviar,
    colocar(datos: Record<string, unknown>) {
      area = datos;
      if (!pendiente) {
        const resultado = cola.then(async () => {
          pendiente = undefined;
          if (!cerrada) await transmitir('layout', area);
        });
        pendiente = resultado;
        cola = resultado.catch(() => {});
      }
      return pendiente;
    },
    cerrar() { cerrada = true; return enviar('close'); },
  };
}
