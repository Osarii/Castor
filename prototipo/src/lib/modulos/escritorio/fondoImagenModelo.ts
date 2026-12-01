export interface Pixeles { ancho: number; alto: number }
export interface ImagenGuardada {
  imagen: Blob;
  fija: Blob;
  preparada?: 1;
  original?: Pixeles;
  reducida?: { pixeles: Pixeles; pantalla: Pixeles };
}

/** Cubrir necesita la mayor escala de ambos ejes; Contener nunca pide más. */
export function tamanoFondo(imagen: Pixeles, pantalla: Pixeles): Pixeles {
  const escala = Math.min(1, Math.max(pantalla.ancho / imagen.ancho, pantalla.alto / imagen.alto));
  return { ancho: Math.max(1, Math.ceil(imagen.ancho * escala)), alto: Math.max(1, Math.ceil(imagen.alto * escala)) };
}

export function usarReducida(registro: ImagenGuardada, ajuste: string, pantalla: Pixeles) {
  return !!registro.reducida && ajuste !== 'centrar'
    && pantalla.ancho <= registro.reducida.pantalla.ancho && pantalla.alto <= registro.reducida.pantalla.alto;
}
