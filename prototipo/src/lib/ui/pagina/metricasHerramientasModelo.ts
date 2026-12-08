import type { Nota } from '$lib/modulos/cerebro/modelo';
import type { Pregunta } from '$lib/modulos/cerebro/preguntas';
import type { Cambio } from '$lib/modulos/inspector/servicio';
import type { Nota as NotaLocal } from '$lib/modulos/notas/coleccionNotasModelo';
import type { EstadoReporte } from '$lib/servicios/escuchaComun';
import type { Reunion } from '$lib/tipos';

export function resumirMemoria(vigentes: readonly Nota[]) {
  const lecciones = vigentes.filter(nota => nota.tipo === 'leccion' || nota.caduca !== undefined).length;
  return {
    notas: vigentes.length - lecciones,
    lecciones,
    archivos: new Set(vigentes.flatMap(nota => nota.archivos)).size,
  };
}

export function contarTareasConPreguntas(preguntas: readonly Pregunta[]) {
  return new Set(preguntas.map(({ objetivo, tarea }) => JSON.stringify([objetivo, tarea]))).size;
}

export function resumirReuniones(reuniones: readonly Reunion[]) {
  return {
    total: reuniones.length,
    clientes: new Set(reuniones.map(reunion => reunion.cliente).filter(Boolean)).size,
    consultables: reuniones.filter(reunion => reunion.id).length,
  };
}

export function resumirReportes(reportes: readonly { status: EstadoReporte }[]) {
  return {
    bandeja: reportes.filter(reporte => reporte.status === 'nuevo').length,
    seguimiento: reportes.filter(reporte => reporte.status === 'en_revision' || reporte.status === 'planificado').length,
    resueltos: reportes.filter(reporte => reporte.status === 'resuelto').length,
    cerrados: reportes.filter(reporte => reporte.status === 'cerrado').length,
  };
}

export function ultimaEdicion(notas: readonly NotaLocal[]) {
  let ultima: string | null = null;
  for (const { fecha } of notas) {
    if (fecha && (!ultima || Date.parse(fecha) > Date.parse(ultima))) ultima = fecha;
  }
  return ultima;
}

export function resumirCambios(cambios: readonly Cambio[]) {
  return {
    total: cambios.length,
    sinSeguimiento: cambios.filter(cambio => cambio.estado === '??').length,
    protegidos: cambios.filter(cambio => cambio.aviso).length,
  };
}

export function contarValoresDistintos(valores: readonly string[]): number {
  return new Set(valores).size;
}
