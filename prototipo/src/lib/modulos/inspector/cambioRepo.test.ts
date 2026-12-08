import { expect, test } from 'bun:test';
import { arbolCambios } from './cambiosArbolModelo';
import { esImagen } from '../proyecto/diffModelo';

// Ejecuta la lógica del componente con efectos controlados, sin DOM ni IPC real.
test('cambiar carpeta borra selección e invalida una lectura pendiente de la anterior', async () => {
  const fuente = await Bun.file(new URL('./Inspector.svelte', import.meta.url)).text();
  const script = fuente.split('<script lang="ts">')[1].split('</script>')[0]
    .replace(/^  import .*;$/gm, '')
    .replace(/\$state(?:<[^;]+?>)?\(/g, 'crearEstado(');
  const efectos: (() => void)[] = [];
  let resolver!: (texto: string) => void;
  const crear = new Function('$props', 'crearEstado', '$effect', '$derived', 'duraciones', 'untrack', 'contenido', 'diferencias', 'cambios', 'arbolCambios', 'esImagen',
    new Bun.Transpiler({ loader: 'ts' }).transformSync(`${script}
      return { elegir, cambiarRepo(r: string) { repo = r; }, estado: () => ({ ruta, texto, error, cargando, lista }) };`));
  const inspector = crear(() => ({ repo: '/A' }), (v: unknown) => v, (e: () => void) => efectos.push(e), (v: unknown) => v, { control: 0 }, (f: () => void) => f(),
    () => new Promise<string>(r => { resolver = r; }), async () => [], async () => [], arbolCambios, esImagen);
  expect(fuente).toContain('rutaActiva={ruta}');
  expect(fuente).toContain("aria-current={c.ruta === ruta ? 'true' : undefined}");
  efectos.forEach(e => e());
  const pendiente = inspector.elegir('archivo.ts', null);
  expect(inspector.estado().ruta).toBe('archivo.ts');
  inspector.cambiarRepo('/B');
  efectos.forEach(e => e());
  resolver('Contenido privado de A');
  await pendiente;
  expect(inspector.estado()).toEqual({ ruta: '', texto: '', error: '', cargando: false, lista: [] });
});
