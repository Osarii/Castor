export const CLAVE_ACCESIBILIDAD = 'castor-accesibilidad-v1';
export const TAMANIOS_TEXTO = [75, 90, 100, 110, 125, 150] as const;
export const MODOS_COLOR = ['normal', 'rojo-verde', 'azul-amarillo', 'sin-color'] as const;
export type ModoColor = typeof MODOS_COLOR[number];
export interface PreferenciasAccesibilidad {
  texto: number;
  colores: ModoColor;
  reducirMovimiento: boolean;
}
export const ACCESIBILIDAD_PREDETERMINADA: Readonly<PreferenciasAccesibilidad> = {
  texto: 100, colores: 'normal', reducirMovimiento: false,
};

export function normalizarAccesibilidad(valor: unknown): PreferenciasAccesibilidad {
  const datos = valor && typeof valor === 'object' ? valor as Record<string, unknown> : {};
  return {
    texto: typeof datos.texto === 'number' && TAMANIOS_TEXTO.some(t => t === datos.texto) ? datos.texto : 100,
    colores: MODOS_COLOR.includes(datos.colores as ModoColor) ? datos.colores as ModoColor : 'normal',
    reducirMovimiento: datos.reducirMovimiento === true,
  };
}

export function leerAccesibilidad(texto: string | null): PreferenciasAccesibilidad {
  try { return normalizarAccesibilidad(JSON.parse(texto ?? 'null')); }
  catch { return { ...ACCESIBILIDAD_PREDETERMINADA }; }
}
