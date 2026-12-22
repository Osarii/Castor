import { curvaDe, type NombreCurva } from './curvasModelo';

/** `cada` separa a los vecinos; `total` reparte ese tiempo entre todos y tiene prioridad. */
export type Escalonado = {
  cada?: number;
  total?: number;
  desde?: 'inicio' | 'centro' | 'extremos' | 'final' | 'azar' | number;
  /** Filas y columnas: la espera crece con la distancia dentro de la cuadrícula. */
  rejilla?: readonly [filas: number, columnas: number];
  eje?: 'x' | 'y';
  curva?: NombreCurva;
  /** El mismo número repite el mismo orden al azar. */
  semilla?: number;
};

export function azarFijo(semilla: number) {
  let estado = semilla >>> 0;
  return () => {
    estado = (estado + 0x6d2b79f5) >>> 0;
    let t = estado;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

function distancias(cantidad: number, { desde = 'inicio', rejilla, eje, semilla = 1 }: Escalonado) {
  if (desde === 'azar') {
    const azar = azarFijo(semilla);
    const orden = Array.from({ length: cantidad }, (_, i) => i);
    for (let i = cantidad - 1; i > 0; i--) {
      const j = Math.floor(azar() * (i + 1));
      [orden[i], orden[j]] = [orden[j], orden[i]];
    }
    return orden;
  }
  const columnas = Math.max(1, rejilla?.[1] ?? cantidad);
  const filas = rejilla ? Math.max(1, rejilla[0]) : 1;
  const punto = (i: number) => ({ x: i % columnas, y: Math.floor(i / columnas) });
  const centro = { x: (columnas - 1) / 2, y: (filas - 1) / 2 };
  const origen = typeof desde === 'number' ? punto(desde)
    : desde === 'inicio' ? { x: 0, y: 0 }
      : desde === 'final' ? { x: columnas - 1, y: filas - 1 } : centro;
  const lejos = (i: number) => {
    const p = punto(i), x = p.x - origen.x, y = p.y - origen.y;
    return eje === 'x' ? Math.abs(x) : eje === 'y' ? Math.abs(y) : Math.hypot(x, y);
  };
  const lista = Array.from({ length: cantidad }, (_, i) => lejos(i));
  if (desde !== 'extremos') return lista;
  const maximo = Math.max(...lista);
  return lista.map(d => maximo - d);
}

/** Segundos de espera de cada elemento. El primero en salir siempre espera cero. */
export function repartir(cantidad: number, escalonado: Escalonado): number[] {
  if (cantidad < 1) return [];
  const crudas = distancias(cantidad, escalonado);
  const minimo = Math.min(...crudas);
  const lista = crudas.map(d => d - minimo);
  const maximo = Math.max(...lista);
  if (!maximo) return lista;
  const total = Math.max(0, escalonado.total ?? (escalonado.cada ?? 0) * maximo);
  const curva = curvaDe(escalonado.curva ?? 'lineal');
  return lista.map(d => total * curva(d / maximo));
}
