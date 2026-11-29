import { expect, test } from 'bun:test';
import { leerNotas, guardarNotas, copiarNotas, exportarNotas } from './notasModelo';

const texto = '# Próxima revisión\r\n\r\nTildes: áéíóú, ñ; 🦋\n<script>sin procesar</script>\n';

function sustituir(objeto: object, propiedad: string, valor: unknown): () => void {
  const previo = Object.getOwnPropertyDescriptor(objeto, propiedad);
  Object.defineProperty(objeto, propiedad, { configurable: true, value: valor });
  return () => {
    if (previo) Object.defineProperty(objeto, propiedad, previo);
    else Reflect.deleteProperty(objeto, propiedad);
  };
}

test('las notas persisten en el dispositivo y avisan si no se pueden guardar', () => {
  const previo = Object.getOwnPropertyDescriptor(globalThis, 'localStorage');
  let valor = '';
  Object.defineProperty(globalThis, 'localStorage', { configurable:true, value:{ getItem:() => valor, setItem:(_k:string, texto:string) => { valor = texto; } } });
  try {
    expect(guardarNotas('Revisar fase 2')).toBe(true);
    expect(leerNotas()).toBe('Revisar fase 2');
    Object.defineProperty(globalThis, 'localStorage', { configurable:true, value:{ getItem:() => { throw Error(); }, setItem:() => { throw Error(); } } });
    expect(leerNotas()).toBe('');
    expect(guardarNotas('Sin guardar')).toBe(false);
  } finally {
    if (previo) Object.defineProperty(globalThis, 'localStorage', previo);
    else Reflect.deleteProperty(globalThis, 'localStorage');
  }
});

test('copia el texto actual intacto aunque falle el guardado local', async () => {
  let copiado = '';
  const restaurarAlmacen = sustituir(globalThis, 'localStorage', {
    setItem: () => { throw Error('Sin espacio'); },
  });
  const restaurarNavegador = sustituir(globalThis, 'navigator', {
    clipboard: { writeText: async (valor: string) => { copiado = valor; } },
  });
  try {
    expect(guardarNotas(texto)).toBe(false);
    await copiarNotas(texto);
    expect(copiado).toBe(texto);
  } finally {
    restaurarNavegador();
    restaurarAlmacen();
  }
});

test('propaga el rechazo o la ausencia del portapapeles para informar el error', async () => {
  const restaurar = sustituir(globalThis, 'navigator', {
    clipboard: { writeText: async () => { throw Error('Permiso denegado'); } },
  });
  try {
    await expect(copiarNotas(texto)).rejects.toThrow('Permiso denegado');
  } finally { restaurar(); }
  const restaurarSinClipboard = sustituir(globalThis, 'navigator', {});
  try {
    await expect(copiarNotas(texto)).rejects.toThrow();
  } finally { restaurarSinClipboard(); }
});

test('exporta bytes UTF-8 sin transformar y limpia los recursos incluso ante error', async () => {
  for (const fallo of ['', 'crear', 'adjuntar', 'descargar', 'retirar', 'url']) {
    let blob: Blob | undefined;
    let revocada = '';
    let adjunto = false;
    let retirado = false;
    let pulsado = false;
    const fallar = (paso: string) => { if (fallo === paso) throw Error(paso); };
    const enlace = {
      href: '', download: '',
      click: () => { pulsado = true; fallar('descargar'); },
      remove: () => { retirado = true; adjunto = false; fallar('retirar'); },
    };
    const restaurar = [
      sustituir(globalThis, 'localStorage', {
        setItem: () => { throw Error('Sin espacio'); },
      }),
      sustituir(URL, 'createObjectURL', (valor: Blob) => {
        blob = valor;
        fallar('url');
        return 'blob:notas';
      }),
      sustituir(URL, 'revokeObjectURL', (url: string) => { revocada = url; }),
      sustituir(globalThis, 'document', {
        createElement: (etiqueta: string) => {
          expect(etiqueta).toBe('a');
          fallar('crear');
          return enlace;
        },
        body: { appendChild: (elemento: unknown) => {
          expect(elemento).toBe(enlace);
          adjunto = true;
          fallar('adjuntar');
        } },
      }),
    ];
    try {
      expect(guardarNotas(texto)).toBe(false);
      if (fallo) expect(() => exportarNotas(texto)).toThrow(fallo);
      else exportarNotas(texto);
      expect(blob?.type).toBe('text/markdown;charset=utf-8');
      expect(new Uint8Array(await blob!.arrayBuffer())).toEqual(new TextEncoder().encode(texto));
      expect(adjunto).toBe(false);
      expect(revocada).toBe(fallo === 'url' ? '' : 'blob:notas');
      expect(retirado).toBe(!['crear', 'url'].includes(fallo));
      if (!['crear', 'url'].includes(fallo)) {
        expect(enlace.href).toBe('blob:notas');
        expect(enlace.download).toBe('quimera-notas.md');
      }
      expect(pulsado).toBe(['', 'descargar', 'retirar'].includes(fallo));
    } finally { restaurar.reverse().forEach((restaurarPropiedad) => restaurarPropiedad()); }
  }
});
