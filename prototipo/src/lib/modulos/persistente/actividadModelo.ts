import type {
  ArchivoCambiado,
  ChurnCuadros,
  LineaDiff,
  PasoLineaActividad,
} from '$lib/servicios/vistaCambios';

export const MAX_FALLOS_SONDEO = 5;

export interface EstadoFallosSondeo {
  fallosConsecutivos: number;
  detener: boolean;
}

export function registrarFalloSondeo(
  fallosActuales: number,
  maxFallos = MAX_FALLOS_SONDEO,
): EstadoFallosSondeo {
  const fallosConsecutivos = fallosActuales + 1;
  return {
    fallosConsecutivos,
    detener: fallosConsecutivos >= maxFallos,
  };
}

export function fusionarPasosActividad(
  actuales: PasoLineaActividad[],
  nuevos: PasoLineaActividad[],
): PasoLineaActividad[] {
  const mapa = new Map<string, PasoLineaActividad>();
  for (const existente of actuales) mapa.set(existente.id, existente);
  for (const entrante of nuevos) mapa.set(entrante.id, entrante);
  return Array.from(mapa.values());
}

export function calcularChurnLocal(agregadas: number, borradas: number): ChurnCuadros {
  const total = agregadas + borradas;
  if (total <= 0) return { verdes: 0, rojos: 0 };
  const verdes = Math.min(5, Math.floor((agregadas * 5 + Math.floor(total / 2)) / total));
  return { verdes, rojos: 5 - verdes };
}

export function extraerLineasDiffDeTexto(texto: string): LineaDiff[] {
  const lineas: LineaDiff[] = [];
  let numAntes = 1;
  let numDespues = 1;
  for (const raw of texto.split('\n')) {
    if (raw.startsWith('+++') || raw.startsWith('---') || raw.startsWith('@@')) continue;
    if (raw.startsWith('+')) {
      lineas.push({ tipo: 'agregada', contenido: raw.slice(1), num_antes: null, num_despues: numDespues });
      numDespues += 1;
    } else if (raw.startsWith('-')) {
      lineas.push({ tipo: 'quitada', contenido: raw.slice(1), num_antes: numAntes, num_despues: null });
      numAntes += 1;
    } else {
      const contenido = raw.startsWith(' ') ? raw.slice(1) : raw;
      lineas.push({ tipo: 'igual', contenido, num_antes: numAntes, num_despues: numDespues });
      numAntes += 1;
      numDespues += 1;
    }
  }
  return lineas;
}

export function diffLineasLocal(antes: string, despues: string): LineaDiff[] {
  if (!antes && !despues) return [];
  const a = antes ? antes.split('\n') : [];
  const d = despues ? despues.split('\n') : [];
  const n = a.length;
  const m = d.length;
  const lcs: number[][] = Array.from({ length: n + 1 }, () => Array<number>(m + 1).fill(0));
  for (let i = n - 1; i >= 0; i -= 1) {
    for (let j = m - 1; j >= 0; j -= 1) {
      lcs[i][j] = a[i] === d[j] ? lcs[i + 1][j + 1] + 1 : Math.max(lcs[i + 1][j], lcs[i][j + 1]);
    }
  }
  const resultado: LineaDiff[] = [];
  let i = 0;
  let j = 0;
  let na = 1;
  let nd = 1;
  while (i < n || j < m) {
    if (i < n && j < m && a[i] === d[j]) {
      resultado.push({ tipo: 'igual', contenido: a[i], num_antes: na, num_despues: nd });
      i += 1;
      j += 1;
      na += 1;
      nd += 1;
    } else if (i < n && (j === m || lcs[i + 1][j] >= lcs[i][j + 1])) {
      resultado.push({ tipo: 'quitada', contenido: a[i], num_antes: na, num_despues: null });
      i += 1;
      na += 1;
    } else {
      resultado.push({ tipo: 'agregada', contenido: d[j], num_antes: null, num_despues: nd });
      j += 1;
      nd += 1;
    }
  }
  return resultado;
}

function esPasoEdicion(paso: PasoLineaActividad): boolean {
  return (
    paso.tipo === 'edit' ||
    paso.tipo === 'write' ||
    paso.tipo === 'patch' ||
    paso.cuerpoTipo === 'diff'
  );
}

/**
 * Deriva la lista de archivos modificados a partir de los pasos de actividad en vivo.
 */
export function extraerArchivosCambiados(pasos: PasoLineaActividad[]): ArchivoCambiado[] {
  const porRuta = new Map<string, ArchivoCambiado>();
  for (const paso of pasos) {
    if (!paso.ruta || !esPasoEdicion(paso)) continue;
    const lineas =
      paso.lineasDiff && paso.lineasDiff.length > 0
        ? paso.lineasDiff
        : paso.cuerpoTipo === 'diff' && paso.cuerpo
          ? extraerLineasDiffDeTexto(paso.cuerpo)
          : [];
    let agregadas = 0;
    let borradas = 0;
    for (const l of lineas) {
      if (l.tipo === 'agregada') agregadas += 1;
      else if (l.tipo === 'quitada') borradas += 1;
    }
    const previo = porRuta.get(paso.ruta);
    const totalAgregadas = (previo?.agregadas ?? 0) + agregadas;
    const totalBorradas = (previo?.borradas ?? 0) + borradas;
    porRuta.set(paso.ruta, {
      ruta: paso.ruta,
      estado: previo?.estado ?? (paso.tipo === 'write' ? 'A' : 'M'),
      agregadas: totalAgregadas,
      borradas: totalBorradas,
      churn: calcularChurnLocal(totalAgregadas, totalBorradas),
    });
  }
  return Array.from(porRuta.values());
}

/**
 * Obtiene las líneas de diff asociadas a una ruta a partir de los pasos en vivo.
 */
export function obtenerDiffDeRuta(pasos: PasoLineaActividad[], ruta: string | null): LineaDiff[] {
  if (!ruta) return [];
  for (let i = pasos.length - 1; i >= 0; i -= 1) {
    const paso = pasos[i];
    if (paso.ruta !== ruta) continue;
    if (paso.lineasDiff && paso.lineasDiff.length > 0) return paso.lineasDiff;
    if (paso.cuerpoTipo === 'diff' && paso.cuerpo) return extraerLineasDiffDeTexto(paso.cuerpo);
  }
  return [];
}

export function resumenActividadLocal(lista: PasoLineaActividad[]): string {
  let comandos = 0;
  let ediciones = 0;
  let lecturas = 0;
  let salidas = 0;
  for (const p of lista) {
    if (p.tipo === 'exec') comandos += 1;
    else if (p.tipo === 'edit' || p.tipo === 'write' || p.tipo === 'patch') ediciones += 1;
    else if (p.tipo === 'read') lecturas += 1;
    else if (p.tipo === 'salida') salidas += 1;
  }
  const partes: string[] = [];
  if (comandos > 0) partes.push(`${comandos} ${comandos === 1 ? 'comando' : 'comandos'}`);
  if (ediciones > 0) partes.push(`${ediciones} ${ediciones === 1 ? 'archivo editado' : 'archivos editados'}`);
  if (lecturas > 0) partes.push(`${lecturas} ${lecturas === 1 ? 'archivo leído' : 'archivos leídos'}`);
  if (salidas > 0) partes.push(`${salidas} ${salidas === 1 ? 'línea de salida' : 'líneas de salida'}`);
  if (partes.length === 0) {
    return `${lista.length} ${lista.length === 1 ? 'acción registrada' : 'acciones registradas'}`;
  }
  return partes.join(' · ');
}
