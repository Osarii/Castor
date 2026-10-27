// Utilidades compartidas por los gráficos SVG de la plantilla (sin dependencias).

export function extremos(valores) {
  const numeros = valores.filter((v) => Number.isFinite(v));
  if (numeros.length === 0) return [0, 1];
  const min = Math.min(0, ...numeros);
  const max = Math.max(...numeros);
  return min === max ? [min, min + 1] : [min, max];
}

// Redondea el máximo hacia arriba a un número "limpio" para las marcas del eje.
export function maximoLimpio(max) {
  if (max <= 0) return 1;
  const potencia = 10 ** Math.floor(Math.log10(max));
  const pasos = [1, 2, 2.5, 5, 10];
  const paso = pasos.find((p) => p * potencia >= max) || 10;
  return paso * potencia;
}

export function marcas(max, cantidad = 4) {
  return Array.from({ length: cantidad + 1 }, (_, i) => (max / cantidad) * i);
}

// Curva suave (monótona en x) a partir de puntos [x, y].
export function trazoSuave(puntos) {
  if (puntos.length === 0) return '';
  if (puntos.length === 1) return `M${puntos[0][0]},${puntos[0][1]}`;
  let d = `M${puntos[0][0]},${puntos[0][1]}`;
  for (let i = 0; i < puntos.length - 1; i += 1) {
    const [x0, y0] = puntos[i];
    const [x1, y1] = puntos[i + 1];
    const cx = (x0 + x1) / 2;
    d += ` C${cx},${y0} ${cx},${y1} ${x1},${y1}`;
  }
  return d;
}

export function prefiereMenosMovimiento() {
  return typeof window !== 'undefined'
    && typeof window.matchMedia === 'function'
    && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
}
