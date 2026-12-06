import type { TareaObjetivo } from '$lib/modulos/persistente/contrato';
import { reservaContinuarFase } from '$lib/modulos/persistente/accionesFaseModelo';

export type Punto = { x: number; y: number };
export type Tamano = { ancho: number; alto: number };
export const tarjetaProyecto = { ancho: 192, alto: 72 };
export const tarjetaFase = { ancho: 152, alto: 56 };
const borde = 18;
type Almacen = Pick<Storage, 'getItem' | 'setItem'>;
const clave = 'quimera:lienzo-proyectos:v1';

export function rejillaProyectos(ids: readonly string[], ancho: number, guardadas: ReadonlyMap<string, Punto>) {
  const paso = tarjetaProyecto.ancho + 24;
  const columnas = Math.max(1, Math.floor((ancho - 2 * borde + 24) / paso));
  return new Map(ids.map((id, i) => [id, guardadas.get(id) ?? {
    x: borde + tarjetaProyecto.ancho / 2 + (i % columnas) * paso,
    y: borde + tarjetaProyecto.alto / 2 + Math.floor(i / columnas) * (tarjetaProyecto.alto + 24),
  }]));
}

export function centroLienzo({ ancho, alto }: Tamano): Punto {
  return { x: Math.max(tarjetaProyecto.ancho / 2 + borde, ancho / 2), y: Math.max(tarjetaProyecto.alto / 2 + borde, alto / 2) };
}

/** Reserva la fila del proyecto. Cuando no cabe la rama, el excedente queda abajo y se alcanza al desplazar el fondo. */
export function desplegarTarjetas(cantidad: number, { ancho, alto }: Tamano): Punto[] {
  const centro = centroLienzo({ ancho, alto });
  const pasoX = tarjetaFase.ancho + 18;
  const pasoY = tarjetaFase.alto + 18;
  const columnas = Math.min(5, Math.max(1, Math.floor((ancho - 2 * borde + 18) / pasoX)));
  const distancia = (tarjetaProyecto.alto + tarjetaFase.alto) / 2 + 28;
  const haciaArriba = Math.max(0, 1 + Math.floor((centro.y - distancia - tarjetaFase.alto / 2 - borde) / pasoY));
  return Array.from({ length: cantidad }, (_, i) => {
    const fila = Math.floor(i / columnas);
    const visibles = Math.min(columnas, cantidad - fila * columnas);
    const lado = fila % 2 === 0 && fila / 2 < haciaArriba ? -1 : 1;
    const nivel = lado === -1 ? fila / 2 : fila - Math.min(haciaArriba, Math.ceil(fila / 2));
    return {
      x: centro.x + ((i % columnas) - (visibles - 1) / 2) * pasoX,
      y: centro.y + lado * (distancia + nivel * pasoY),
    };
  });
}

export function tipoConexion(fase: Pick<TareaObjetivo, 'estado' | 'revision_manual' | 'intentos'>) {
  if (fase.estado === 'verificada' || fase.estado === 'en_curso') return 'progreso';
  if (fase.estado === 'auditoria_incompleta' || fase.estado === 'bloqueada' || reservaContinuarFase(fase)) return 'atencion';
  if (fase.estado === 'fallida_auditoria' || fase.estado === 'fallida' || fase.estado === 'parcial') return 'error';
  return 'pendiente';
}

export function seguirPuntero(origen: Punto, inicio: Punto, muestra: Punto): Punto {
  return { x: origen.x + muestra.x - inicio.x, y: origen.y + muestra.y - inicio.y };
}

export function curvaConexion(origen: Punto, destino: Punto) {
  const centroY = (origen.y + destino.y) / 2;
  return `M ${origen.x} ${origen.y} C ${origen.x} ${centroY} ${destino.x} ${centroY} ${destino.x} ${destino.y}`;
}

export function leerPosiciones(almacen?: Almacen): Map<string, Punto> {
  try {
    const valor: unknown = JSON.parse(almacen?.getItem(clave) ?? '[]');
    if (!Array.isArray(valor)) return new Map();
    return new Map(valor.filter((entrada): entrada is [string, Punto] => Array.isArray(entrada) &&
      typeof entrada[0] === 'string' && !!entrada[1] && Number.isFinite(entrada[1].x) && Number.isFinite(entrada[1].y)));
  } catch { return new Map(); }
}

export function guardarPosiciones(posiciones: ReadonlyMap<string, Punto>, almacen?: Almacen) {
  try { almacen?.setItem(clave, JSON.stringify([...posiciones])); }
  catch { /* La sesión conserva las coordenadas si el almacenamiento no está disponible. */ }
}

export function alternaInspeccionProyecto(detalleClic: number, despuesDeArrastrar: boolean) {
  return !despuesDeArrastrar && detalleClic < 2;
}
