import { expect, test } from 'bun:test';
import { recortarDetalle, resumenArchivo, resumenComando } from './trazaResumen';

test('resume la búsqueda con las cifras que informa ripgrep', () => {
  const comando = "rg -n --stats -e 'disabled' -e 'scrollIntoView' src/ tests/";
  const salida = 'src/header.js:12:disabled\n\n14 matches\n13 matched lines\n4 files contained matches\n12 files searched\n';
  expect(resumenComando(comando, salida))
    .toBe('Buscó «disabled» y «scrollIntoView» en 12 archivos de «src/» y «tests/» (14 coincidencias)');
  expect(resumenComando("rg -n 'disabled|scrollIntoView' src", 'src/header.js:12:disabled'))
    .toBe('Buscó «disabled|scrollIntoView» en «src» (1 línea coincidente)');
  expect(resumenComando("rg -g '*.ts' 'con  espacios' src")).toBe('Buscó «con espacios» en «src»');
  expect(resumenComando("rg --unknown src")).toBe('Buscó texto');
});

test('distingue pruebas, lecturas y comandos cuyos argumentos no puede interpretar', () => {
  expect(resumenComando('bun test src', ' 24 pass\n 0 fail\nRan 24 tests.\n', 0))
    .toBe('Corrió las pruebas (24 pasaron, 0 fallaron)');
  expect(resumenComando('cargo test --lib', 'test result. FAILED. 2 passed; 1 failed;', 101))
    .toBe('Corrió las pruebas (2 pasaron, 1 fallaron) · código de salida 101');
  expect(resumenComando('bun run test', 'salida desconocida')).toBe('Corrió las pruebas');
  expect(resumenComando("sed -n '1,30p' 'docs/Guía rápida.md'")).toBe('Leyó «docs/Guía rápida.md»');
  expect(resumenComando('cat README.md')).toBe('Leyó «README.md»');
  for (const comando of ['cat README.md && git status', 'cat "$RUTA"', 'cat *.md', 'cat "a"b', 'cat a\ncat b']) {
    expect(resumenComando(comando, '', 2)).toBe('Ejecutó un comando · código de salida 2');
  }
  expect(resumenArchivo('Editó', 'src/js/header.js', 12, 3)).toBe('Editó «src/js/header.js» (+12 −3)');
  expect(resumenArchivo('Editó', undefined, 12)).toBe('Editó un archivo');
});

test('acota el detalle técnico por líneas y caracteres', () => {
  const lineas = Array.from({ length: 41 }, (_, i) => `línea ${i + 1}`);
  expect(recortarDetalle(lineas.slice(0, 40).join('\n'))).toBe(lineas.slice(0, 40).join('\n'));
  expect(recortarDetalle(lineas.join('\n'))).toBe(lineas.slice(0, 40).join('\n') + '…');
  expect(recortarDetalle('x'.repeat(2500))).toBe('x'.repeat(1999) + '…');
  expect(recortarDetalle('')).toBeUndefined();
});
