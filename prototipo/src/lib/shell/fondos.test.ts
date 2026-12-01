import { expect, test } from 'bun:test';
import { CLAVE_FONDO, FONDO_INICIAL, MAX_IMAGEN, cuadrosAscii, leerFondo, parFondo, tipoImagen, validarImagen } from './fondos';

test('la preferencia persiste y los datos corruptos vuelven a valores seguros', () => {
  const datos = new Map<string, string>();
  datos.set(CLAVE_FONDO, JSON.stringify({ ...FONDO_INICIAL, tipo:'ascii', ascii:'*\n---\n+', atenuacion:35 }));
  expect(leerFondo(datos.get(CLAVE_FONDO)!)).toEqual({ ...FONDO_INICIAL, tipo:'ascii', ascii:'*\n---\n+', atenuacion:35 });
  expect(cuadrosAscii(leerFondo(datos.get(CLAVE_FONDO)!).ascii)).toEqual(['*', '+']);
  expect(leerFondo('{')).toEqual(FONDO_INICIAL);
  expect(leerFondo('{"tipo":"script","color":"red","atenuacion":999}')).toEqual({ ...FONDO_INICIAL, atenuacion:80 });
});

test('aplicar escribe la preferencia para el siguiente inicio', async () => {
  if (typeof (globalThis as any).$state === 'undefined') (globalThis as any).$state = (valor: unknown) => valor;
  const previo = Object.getOwnPropertyDescriptor(globalThis, 'localStorage');
  const datos = new Map<string, string>();
  Object.defineProperty(globalThis, 'localStorage', { configurable:true, value:{ getItem:(k:string) => datos.get(k) ?? null, setItem:(k:string,v:string) => datos.set(k,v) } });
  try {
    const { aplicarFondo } = await import('./fondos.svelte');
    aplicarFondo({ tipo:'color', color:'#8C0E03' });
    expect(leerFondo(datos.get(CLAVE_FONDO)!)).toEqual({ ...FONDO_INICIAL, tipo:'color', color:'granate' });
  } finally {
    if (previo) Object.defineProperty(globalThis, 'localStorage', previo);
    else Reflect.deleteProperty(globalThis, 'localStorage');
  }
});

test('migra cada color guardado a su par claro y oscuro', () => {
  expect(parFondo('#A9D8E8')).toBe('cielo');
  expect(parFondo('#D8EFF5')).toBe('bruma');
  expect(parFondo('#F6FAF9')).toBe('nieve');
  expect(parFondo('#211B1B')).toBe('noche');
  expect(parFondo('#8C0E03')).toBe('granate');
  expect(leerFondo('{"tipo":"color","color":"#211B1B"}').color).toBe('noche');
});

test('solo admite las firmas y tamaños de imágenes permitidos', async () => {
  const png = new Uint8Array([137,80,78,71,13,10,26,10,0,0,0,0]);
  expect(tipoImagen(png)).toBe('image/png');
  expect((await validarImagen(new File([png], 'fondo.png', { type:'image/png' }))).type).toBe('image/png');
  await expect(validarImagen(new File([png], 'disfraz.svg', { type:'image/svg+xml' }))).rejects.toThrow();
  await expect(validarImagen(new File(['<html>'], 'disfraz.png', { type:'image/png' }))).rejects.toThrow();
  await expect(validarImagen(new File([new Uint8Array(MAX_IMAGEN + 1)], 'grande.png', { type:'image/png' }))).rejects.toThrow();
});
