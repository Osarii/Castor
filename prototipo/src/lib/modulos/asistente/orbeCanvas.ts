import { unidad } from './orbeTiempo';

const TAU = Math.PI * 2;
const PUNTOS = Array.from({ length: 16 }, (_, anillo) => {
  const y = 1 - (anillo + .5) / 8;
  const radio = Math.sqrt(1 - y * y);
  const cantidad = Math.max(4, Math.round(30 * radio));
  return Array.from({ length: cantidad }, (_, i) => {
    const angulo = i / cantidad * TAU + anillo * .35;
    return { x: Math.cos(angulo) * radio, y, z: Math.sin(angulo) * radio };
  });
}).flat();

interface ParametrosOrbe {
  apertura: number;
  opacidad: number;
  giro: number;
  barrido: number;
  vortice: number;
  programa: number;
  estatico: boolean;
}

export function createOrb(canvas: HTMLCanvasElement, tamaño: number, radio: number) {
  const contexto = canvas.getContext('2d');
  const dpr = Math.min(2, globalThis.devicePixelRatio || 1);
  canvas.width = Math.round(tamaño * dpr);
  canvas.height = Math.round(tamaño * dpr);
  contexto?.setTransform(dpr, 0, 0, dpr, 0, 0);
  const medio = tamaño / 2, escalaPunto = radio / 66;
  const proyeccion = PUNTOS.map(() => ({ x: 0, y: 0, radio: 0, alfa: 0, verde: 0, frente: false }));
  const luces = new Float32Array(PUNTOS.length);
  const programas = [1, 0, 0, 0];
  let rotacion = 0, tiempo = 0;

  function dibujar(dt: number, p: ParametrosOrbe, color: string, colorListo: string) {
    if (!contexto) return;
    contexto.clearRect(0, 0, tamaño, tamaño);
    if (p.opacidad <= .001) return;
    tiempo += dt;
    rotacion += dt * p.giro;
    const cos = Math.cos(p.estatico ? .3 : rotacion + p.vortice);
    const sen = Math.sin(p.estatico ? .3 : rotacion + p.vortice);
    const inclinacion = .35, cp = Math.cos(inclinacion), sp = Math.sin(inclinacion);
    const cantidad = PUNTOS.length;
    const recorrido = tiempo * 300 % cantidad, rapido = tiempo * 480 % cantidad;
    const latitud = Math.sin(tiempo * 2.2);
    const decae = Math.exp(-dt / .5);
    for (let i = 0; i < programas.length; i++) {
      const diferencia = Number(i === p.programa) - programas[i];
      programas[i] += Math.sign(diferencia) * Math.min(Math.abs(diferencia), dt / .35);
    }
    for (let i = 0; i < cantidad; i++) {
      const punto = PUNTOS[i], dib = proyeccion[i];
      const u = (1 - punto.y) / 2;
      const aparece = unidad(p.apertura * 1.6 - .6 * u);
      if (!aparece) { dib.alfa = 0; continue; }
      const expansion = 1 - (1 - aparece) ** 3;
      const x = punto.x * cos + punto.z * sen, z = punto.z * cos - punto.x * sen;
      const y = punto.y * cp - z * sp, profundidad = punto.y * sp + z * cp;
      const perspectiva = 2.8 / (2.8 - profundidad);
      const frente = (profundidad + 1) / 2;
      const distancia = Math.abs(i - recorrido), distanciaRapida = Math.abs(i - rapido);
      const foco = Math.max(0, punto.x * Math.cos(tiempo) + punto.z * Math.sin(tiempo) - .65) / .35;
      const luz = Math.max(
        programas[0] * unidad(1 - Math.min(distancia, cantidad - distancia) / 16) ** 2,
        programas[1] * foco ** 2,
        programas[2] * unidad(1 - (punto.y - latitud) ** 2 / .02),
        programas[3] * unidad(1 - Math.min(distanciaRapida, cantidad - distanciaRapida) / 22) ** 2,
      );
      luces[i] = Math.max(luces[i] * decae, luz);
      const brillo = p.estatico ? .28 : luces[i];
      const giro = (1 - aparece) * p.vortice;
      const escala = radio * expansion * perspectiva;
      dib.x = medio + (x * Math.cos(giro) + y * Math.sin(giro)) * escala;
      dib.y = medio + (x * Math.sin(giro) - y * Math.cos(giro)) * escala;
      dib.verde = unidad((p.barrido * 1.4 - u) / .4);
      dib.alfa = expansion * p.opacidad * unidad(.16 + .39 * frente ** 2 + .8 * brillo + .68 * dib.verde);
      dib.radio = (1.15 * (.45 + .75 * frente) * perspectiva + .9 * brillo + .25 * dib.verde) * escalaPunto;
      dib.frente = profundidad >= 0;
    }
    for (const frente of [false, true]) {
      for (const punto of proyeccion) {
        if (punto.frente !== frente || punto.alfa <= .005) continue;
        contexto.fillStyle = color;
        contexto.globalAlpha = punto.alfa * (1 - punto.verde);
        contexto.beginPath();
        contexto.arc(punto.x, punto.y, punto.radio, 0, TAU);
        contexto.fill();
        if (punto.verde > 0) {
          contexto.fillStyle = colorListo;
          contexto.globalAlpha = punto.alfa * punto.verde;
          contexto.fill();
        }
      }
    }
    contexto.globalAlpha = 1;
  }

  return { dibujar };
}
