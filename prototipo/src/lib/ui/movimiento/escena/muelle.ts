import { porCuadro } from '../cuadro';

export type Muelle = { valor: number; velocidad: number };

/**
 * Avanza un resorte críticamente amortiguado con su solución exacta.
 * Llega sin rebotar, conserva la velocidad si cambia el destino y da lo mismo a 60 que a 120 Hz.
 */
export function avanzarMuelle({ valor, velocidad }: Muelle, destino: number, segundos: number, respuesta: number): Muelle {
  if (respuesta <= 0) return { valor: destino, velocidad: 0 };
  const w = 2 * Math.PI / respuesta;
  const distancia = valor - destino, c = velocidad + w * distancia, e = Math.exp(-w * segundos);
  return { valor: destino + (distancia + c * segundos) * e, velocidad: (velocidad - w * c * segundos) * e };
}

type Tarea = (segundos: number, ahora: number) => boolean;
const tareas = new Set<Tarea>();
let previo: number | undefined;

/** Un solo reloj para toda la escena. Se apaga cuando nadie tiene trabajo. */
const reloj = porCuadro(ahora => {
  // Tras una pausa larga se avanza un paso corto para que nada salte.
  const segundos = previo === undefined ? 1 / 60 : Math.min(.05, Math.max(0, (ahora - previo) / 1000));
  previo = ahora;
  for (const tarea of [...tareas]) if (tareas.has(tarea) && !tarea(segundos, ahora)) tareas.delete(tarea);
  if (tareas.size) reloj.pedir(); else previo = undefined;
});
export function despertar(tarea: Tarea) { tareas.add(tarea); reloj.pedir(); }
export function dormir(tarea: Tarea) { tareas.delete(tarea); }

export type Seguidor = {
  /** Cambia el destino. El movimiento continúa desde el valor y la velocidad actuales. */
  ir: (...destinos: number[]) => void;
  /** Coloca los valores sin recorrido. */
  fijar: (...valores: number[]) => void;
  matar: () => void;
};

/** Persigue uno o varios valores con suavidad. Escribe una vez por cuadro y descansa al llegar. */
export function seguidor(iniciales: readonly number[], escribir: (...valores: number[]) => void,
  { respuesta = .45, precision = .01 }: { respuesta?: number; precision?: number } = {}): Seguidor {
  let muelles: Muelle[] = iniciales.map(valor => ({ valor, velocidad: 0 }));
  let destinos = [...iniciales];
  const tarea: Tarea = segundos => {
    muelles = muelles.map((m, i) => avanzarMuelle(m, destinos[i], segundos, respuesta));
    const quieto = muelles.every((m, i) => Math.abs(m.valor - destinos[i]) < precision && Math.abs(m.velocidad) < precision * 10);
    if (quieto) muelles = destinos.map(valor => ({ valor, velocidad: 0 }));
    escribir(...muelles.map(m => m.valor));
    return !quieto;
  };
  return {
    ir(...nuevos) {
      if (nuevos.every((n, i) => n === destinos[i])) return;
      destinos = nuevos;
      despertar(tarea);
    },
    fijar(...valores) {
      dormir(tarea);
      destinos = valores;
      muelles = valores.map(valor => ({ valor, velocidad: 0 }));
      escribir(...valores);
    },
    matar: () => dormir(tarea),
  };
}
