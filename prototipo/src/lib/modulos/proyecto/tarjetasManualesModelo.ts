export type VistaTareas = 'lista' | 'tablero';
export type TarjetaManual = { id: string; texto: string; comentarios: string[]; columnaAnterior?: string };
export type PropuestaTablero = { id: string; texto: string };
export type PreferenciasTablero = {
  vistaTablero: VistaTareas;
  manuales: TarjetaManual[];
  propuestasResueltas: string[];
};

export function claveTableroProyecto(proyectoId: string) {
  return `castor:tablero:${proyectoId}`;
}

export function crearTarjetaManual(id: string, texto: string): TarjetaManual {
  return { id, texto, comentarios: [] };
}

export function leerPreferenciasTablero(datos: Partial<PreferenciasTablero> & { kanban?: unknown }): PreferenciasTablero {
  const manuales = Array.isArray(datos.manuales) ? datos.manuales : [];
  if (!Array.isArray(datos.manuales) && Array.isArray(datos.kanban)) {
    datos.kanban.forEach((tarjeta: unknown, indice) => {
      if (!tarjeta || typeof tarjeta !== 'object' || !('texto' in tarjeta) || typeof tarjeta.texto !== 'string') return;
      const id = 'id' in tarjeta && typeof tarjeta.id === 'string' ? tarjeta.id : '';
      const columnaAnterior = 'columna' in tarjeta && typeof tarjeta.columna === 'string' ? tarjeta.columna : undefined;
      manuales.push({ ...crearTarjetaManual(`kanban:${indice}:${id}`, tarjeta.texto), columnaAnterior });
    });
  }
  return {
    vistaTablero: datos.vistaTablero === 'tablero' ? 'tablero' : 'lista',
    manuales,
    propuestasResueltas: Array.isArray(datos.propuestasResueltas) ? datos.propuestasResueltas : [],
  };
}

export function moverTarjetaManual(tarjetas: TarjetaManual[], id: string, destino: number): TarjetaManual[] {
  const origen = tarjetas.findIndex(tarjeta => tarjeta.id === id);
  if (origen < 0 || !Number.isInteger(destino) || destino < 0 || destino >= tarjetas.length || origen === destino) return tarjetas;
  const ordenadas = [...tarjetas];
  const [tarjeta] = ordenadas.splice(origen, 1);
  ordenadas.splice(destino, 0, tarjeta);
  return ordenadas;
}

export function propuestaFase(objetivoId: string, faseId: string, texto: string): PropuestaTablero {
  return { id: JSON.stringify([objetivoId, faseId, texto]), texto };
}

export function resolverPropuesta(datos: PreferenciasTablero, propuesta: PropuestaTablero, tarjetaId?: string): PreferenciasTablero {
  if (datos.propuestasResueltas.includes(propuesta.id)) return datos;
  return {
    ...datos,
    propuestasResueltas: [...datos.propuestasResueltas, propuesta.id],
    manuales: tarjetaId ? [...datos.manuales, crearTarjetaManual(tarjetaId, propuesta.texto)] : datos.manuales,
  };
}
