// Del registro de Fiber: cuatro CLI integradas, DeepSeek para revisión por API y Ollama para planificación local.
// Se omiten las CLI de solo detección, las alternativas de API y el agente que requiere configuración propia.
export const proveedoresDiagrama = [
  { id: 'codex', nombre: 'Codex', icono: 'codex' },
  { id: 'claude', nombre: 'Claude Code', icono: 'claude' },
  { id: 'ollama', nombre: 'Ollama', monograma: 'O' },
  { id: 'gemini', nombre: 'Gemini CLI', icono: 'gemini' },
  { id: 'antigravity', nombre: 'Antigravity', icono: 'antigravity' },
  { id: 'deepseek', nombre: 'DeepSeek API', monograma: 'D' },
] as const;

type Punto = { x: number; y: number };
const anchoBase = 480;
const altoBase = 310;

export const tamanoDiagrama = { ancho: anchoBase, alto: altoBase };

export function trazarDiagrama(cantidad: number, ancho: number, alto: number) {
  const unidad = Math.min(ancho / anchoBase, alto / altoBase);
  const centro = { x: ancho / 2, y: alto / 2 };
  const punto = (x: number, y: number): Punto => ({ x: centro.x + x * unidad, y: centro.y + y * unidad });
  const mitadCentral = 58;
  const radio = 25;
  const total = Math.max(0, Math.min(6, Math.floor(cantidad)));
  const izquierda = Math.ceil(total / 2);
  const rutas = Array.from({ length: total }, (_, indice) => {
    const lado = indice < izquierda ? -1 : 1;
    const filas = lado === -1 ? izquierda : total - izquierda;
    const fila = (lado === -1 ? indice : indice - izquierda) - (filas - 1) / 2;
    const x = lado * (filas === 3 && fila === 0 ? 211 : 192);
    const y = fila * 94 + lado * (filas === 1 ? 54 : 12);
    const puerto = fila * 30;
    const inicio = x - lado * radio;
    const fin = lado * mitadCentral;
    const diagonal = Math.abs(puerto - y);
    const quiebre = (inicio + fin + lado * diagonal) / 2;
    return {
      satelite: punto(x, y),
      puntos: [punto(inicio, y), punto(quiebre, y), punto(quiebre - lado * diagonal, puerto), punto(fin, puerto)],
    };
  });
  return { centro, ladoCentral: mitadCentral * 2 * unidad, radio: radio * unidad, radioEsquina: 26 * unidad, rutas };
}

export function ordenPulsos(cantidad: number, reducido: boolean) {
  if (reducido) return [];
  const izquierda = Math.ceil(cantidad / 2);
  const derecha = cantidad - izquierda;
  return Array.from({ length: izquierda }, (_, fila) =>
    fila < derecha ? [fila, cantidad - 1 - fila] : [fila]).flat();
}

export const duracionPulso = 1.15;
export const pausaPulso = .55;

export function cuadrosPulsos(rutas: ReturnType<typeof trazarDiagrama>['rutas'], orden: number[]) {
  const ciclo = orden.length * (duracionPulso + pausaPulso);
  return orden.flatMap((indice, turno) => {
    const puntos = rutas[indice].puntos;
    let distancia = 0;
    const distancias = puntos.map((punto, i) => {
      const anterior = puntos[i - 1];
      if (anterior) distancia += Math.hypot(punto.x - anterior.x, punto.y - anterior.y);
      return distancia;
    });
    const inicio = turno * (duracionPulso + pausaPulso) + pausaPulso;
    return puntos.map(({ x, y }, i) => ({
      transform: `translate(${x}px, ${y}px)`,
      opacity: i === 0 || i === puntos.length - 1 ? 0 : 1,
      offset: Math.min(1, (inicio + distancias[i] / distancia * duracionPulso) / ciclo),
    }));
  });
}
