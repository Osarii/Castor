import { expect, test } from 'bun:test';
import { parse, type AST } from 'svelte/compiler';

const leer = (nombre: string) => Bun.file(new URL(nombre, import.meta.url)).text();

test('Cerebro no importa sus seis vistas hasta que se solicita una sección', async () => {
  const fuente = await leer('./Panel.svelte');
  const ast = parse(fuente, { modern: true });
  const imports = ast.instance?.content.body.filter(n => n.type === 'ImportDeclaration') ?? [];
  expect(imports.map(n => n.source.value).filter(n => String(n).startsWith('./') && /\.svelte$/.test(String(n)))).toEqual(['./Seccion.svelte']);
  for (const vista of ['Preguntas', 'Memoria', 'Directorio', 'Impacto', 'Seguridad', 'Cupos']) {
    expect(fuente).toContain(`cargar={async () => ({ default: (await import("./vistas")).${vista} })}`);
  }
  expect(fuente).not.toMatch(/onMount|\$effect|setInterval|setTimeout/);
});

test('la carga y el montaje están dentro de la rama abierta del details nativo', async () => {
  const fuente = await leer('./Seccion.svelte');
  const ast = parse(fuente, { modern: true });
  const details = ast.fragment.nodes.find((n): n is AST.RegularElement => n.type === 'RegularElement' && n.name === 'details')!;
  expect(details.attributes.some(a => a.type === 'Attribute' && a.name === 'open')).toBe(false);
  expect(fuente).toContain('abierta = $state(false)');
  expect(fuente).toContain('abierta = e.currentTarget.open');
  const rama = details.fragment.nodes.find((n): n is AST.IfBlock => n.type === 'IfBlock')!;
  expect(rama.test).toMatchObject({ type: 'Identifier', name: 'abierta' });
  expect(rama.alternate).toBeNull();
  const contenido = fuente.slice(rama.start, rama.end);
  expect(contenido).toContain('{#await cargar()}');
  expect(contenido).toContain('<modulo.default {...propiedades} />');
  expect(contenido).toContain('<EstadoVacio tipo="cargando"');
  expect(contenido).toContain('<EstadoVacio tipo="error"');
  expect(fuente).not.toMatch(/onMount|\$effect|setInterval|setTimeout/);
});
