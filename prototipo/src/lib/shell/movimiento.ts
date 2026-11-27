// Inspirado en la matemática de Muelle (MIT): https://github.com/crafter-station/Muelle
export function caida(distancia: number, alcance = 90): number {
  const d = Math.min(Math.abs(distancia) / alcance, 1);
  return 1 - 3 * d * d + 2 * d * d * d;
}

export function cuadrosGenio(ventana: DOMRect, hueco: DOMRect): Keyframe[] {
  const alto = ventana.height;
  const desplazamiento = Math.max(0, hueco.bottom - ventana.top);
  const lados = (y: number, curva: number) => {
    const along = hueco.top > ventana.top ? Math.max(0, Math.min(1, (y - ventana.top) / (hueco.top - ventana.top))) : 1;
    const mezcla = (1 - Math.cos(Math.PI * along)) / 2 * curva;
    return [
      (hueco.left - ventana.left) * mezcla,
      ventana.width + (hueco.right - ventana.right) * mezcla,
    ];
  };
  return Array.from({ length: 17 }, (_, i) => {
    const t = i / 16;
    const b = Math.min(t / .5, 1);
    const curva = b * b * (3 - 2 * b);
    const x = Math.max(0, Math.min(1, (t - .15) / .85));
    const bajar = x * x * desplazamiento;
    const visible = Math.max(0, Math.min(alto, hueco.bottom - ventana.top - bajar));
    const puntos = Array.from({ length: 13 }, (_, j) => {
      const y = visible * j / 12;
      const [izquierda, derecha] = lados(ventana.top + bajar + y, curva);
      return { y, izquierda, derecha };
    });
    const poligono = [...puntos.map(p => `${p.izquierda}px ${p.y}px`), ...puntos.slice().reverse().map(p => `${p.derecha}px ${p.y}px`)];
    return { offset:t, transform:`translate3d(0, ${bajar}px, 0)`, clipPath:`polygon(${poligono.join(',')})`, opacity:1 - x * x };
  });
}
